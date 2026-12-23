package app.flaris.ble

import android.Manifest
import android.annotation.SuppressLint
import android.bluetooth.BluetoothAdapter
import android.bluetooth.BluetoothDevice
import android.bluetooth.BluetoothGatt
import android.bluetooth.BluetoothGattCallback
import android.bluetooth.BluetoothGattCharacteristic
import android.bluetooth.BluetoothGattDescriptor
import android.bluetooth.BluetoothManager
import android.bluetooth.BluetoothProfile
import android.bluetooth.le.ScanCallback
import android.bluetooth.le.ScanRecord
import android.bluetooth.le.ScanResult
import android.bluetooth.le.ScanSettings
import android.content.Context
import android.content.pm.PackageManager
import android.os.Build
import android.util.Log
import androidx.core.content.ContextCompat
import uniffi.flaris_ffi.FfiGattWrite
import uniffi.flaris_ffi.FlarisController
import java.util.UUID
import java.util.concurrent.ConcurrentHashMap
import java.util.concurrent.ConcurrentLinkedQueue
import java.util.concurrent.atomic.AtomicBoolean

private val CCCD_UUID: UUID = UUID.fromString("00002902-0000-1000-8000-00805f9b34fb")

/**
 * Production Android BLE bridge enhanced with Zengge (`com.zengge.blev2`) discovery & GATT mechanics:
 * - Parses Manufacturer Specific Data (0x5A00 / 0x005A), Service Data (`fe00`, `ffff`, `fff6`), and raw AD bytes.
 * - Uses LOW_LATENCY + MATCH_MODE_AGGRESSIVE + reportDelay=0 for immediate strip discovery.
 * - Also checks already-connected GATT devices (`getConnectedDevices(GATT)`).
 * - Resolves Zengge (`ff01`/`ff11`) and ELK-BLEDOM (`fff3`/`ffe1`/`ffe9`) write characteristics,
 *   enables notify CCCD (`ff02`/`ff22`/`fff4`/`ffe2`), and serializes writes so Android never drops frames.
 */
class AndroidBleBridge(
    private val context: Context,
    private val controller: FlarisController,
    private val onDevicesChanged: () -> Unit,
) {
    private val bluetoothManager: BluetoothManager? =
        context.getSystemService(Context.BLUETOOTH_SERVICE) as? BluetoothManager
    private val adapter: BluetoothAdapter? get() = bluetoothManager?.adapter
    private val gatts = ConcurrentHashMap<String, BluetoothGatt>()
    private val resolvedWriteChars = ConcurrentHashMap<String, BluetoothGattCharacteristic>()
    private val pendingWrites = ConcurrentLinkedQueue<FfiGattWrite>()
    private val writeInFlight = AtomicBoolean(false)

    @Volatile
    private var lastWriteDispatchMs = 0L

    @Volatile
    private var lastNotifyMs = 0L

    fun requiredPermissions(): Array<String> =
        if (Build.VERSION.SDK_INT >= Build.VERSION_CODES.S) {
            arrayOf(
                Manifest.permission.BLUETOOTH_SCAN,
                Manifest.permission.BLUETOOTH_CONNECT,
            )
        } else {
            arrayOf(
                Manifest.permission.ACCESS_FINE_LOCATION,
            )
        }

    fun hasBlePermissions(): Boolean = requiredPermissions().all { perm ->
        ContextCompat.checkSelfPermission(context, perm) == PackageManager.PERMISSION_GRANTED
    }

    fun isBluetoothEnabled(): Boolean = adapter?.isEnabled == true

    private fun throttledNotifyUi() {
        val now = System.currentTimeMillis()
        if (now - lastNotifyMs >= 150L) {
            lastNotifyMs = now
            onDevicesChanged()
        }
    }

    private fun extractAdvertisementMetadata(record: ScanRecord?): Pair<List<String>, List<UShort>> {
        if (record == null) return emptyList<String>() to emptyList()
        val uuids = LinkedHashSet<String>()
        val manufIds = LinkedHashSet<UShort>()

        record.serviceUuids?.forEach { uuids.add(it.uuid.toString().lowercase()) }
        record.serviceData?.keys?.forEach { uuids.add(it.uuid.toString().lowercase()) }

        val msd = record.manufacturerSpecificData
        if (msd != null) {
            for (i in 0 until msd.size()) {
                manufIds.add(msd.keyAt(i).toUShort())
            }
        }

        // Also parse raw AD structures (AD type 0xFF = Manufacturer Specific Data, 0x16 = 16-bit Service Data)
        val raw = record.bytes
        if (raw != null) {
            var idx = 0
            while (idx < raw.size) {
                val len = raw[idx].toInt() and 0xFF
                if (len == 0 || idx + len >= raw.size) break
                val adType = raw[idx + 1].toInt() and 0xFF
                if (adType == 0xFF && len >= 3) {
                    val lo = raw[idx + 2].toInt() and 0xFF
                    val hi = raw[idx + 3].toInt() and 0xFF
                    val cidLe = (hi shl 8) or lo
                    val cidBe = (lo shl 8) or hi
                    manufIds.add(cidLe.toUShort())
                    manufIds.add(cidBe.toUShort())
                } else if (adType == 0x16 && len >= 3) {
                    val lo = raw[idx + 2].toInt() and 0xFF
                    val hi = raw[idx + 3].toInt() and 0xFF
                    val svc16 = String.format("%04x", (hi shl 8) or lo)
                    uuids.add("0000$svc16-0000-1000-8000-00805f9b34fb")
                }
                idx += len + 1
            }
        }

        return uuids.toList() to manufIds.toList()
    }

    private val scanCallback = object : ScanCallback() {
        @SuppressLint("MissingPermission")
        override fun onScanResult(callbackType: Int, result: ScanResult) {
            handleResult(result)
        }

        @SuppressLint("MissingPermission")
        override fun onBatchScanResults(results: MutableList<ScanResult>) {
            for (r in results) handleResult(r)
        }

        @SuppressLint("MissingPermission")
        private fun handleResult(result: ScanResult) {
            val device = result.device ?: return
            val address = device.address ?: return
            val advName = result.scanRecord?.deviceName?.trim().orEmpty()
            val devName = runCatching { device.name?.trim().orEmpty() }.getOrDefault("")
            val rawName = advName.ifEmpty { devName }
            val (uuids, manufIds) = extractAdvertisementMetadata(result.scanRecord)

            controller.ingestBleScanResult(
                id = address,
                name = rawName,
                rssi = result.rssi.toShort(),
                serviceUuids = uuids,
                manufacturerIds = manufIds,
            )
            throttledNotifyUi()
        }
    }

    @SuppressLint("MissingPermission")
    private fun ingestAlreadyConnectedGattDevices() {
        val mgr = bluetoothManager ?: return
        runCatching {
            val connected = mgr.getConnectedDevices(BluetoothProfile.GATT)
            for (dev in connected) {
                val address = dev.address ?: continue
                val name = runCatching { dev.name?.trim().orEmpty() }.getOrDefault("")
                controller.ingestBleScanResult(
                    id = address,
                    name = name,
                    rssi = (-40).toShort(),
                    serviceUuids = emptyList(),
                    manufacturerIds = emptyList(),
                )
            }
        }
    }

    @SuppressLint("MissingPermission")
    fun startScan(): String? {
        if (!hasBlePermissions()) {
            return "Нужны разрешения Bluetooth для поиска лент"
        }
        val bt = adapter ?: return "Bluetooth-адаптер недоступен"
        if (!bt.isEnabled) {
            return "Включите Bluetooth на устройстве"
        }
        ingestAlreadyConnectedGattDevices()

        val scanner = bt.bluetoothLeScanner ?: return "BLE-сканер недоступен"
        val settings = ScanSettings.Builder()
            .setReportDelay(0L)
            .setScanMode(ScanSettings.SCAN_MODE_LOW_LATENCY)
            .setCallbackType(ScanSettings.CALLBACK_TYPE_ALL_MATCHES)
            .setMatchMode(ScanSettings.MATCH_MODE_AGGRESSIVE)
            .setNumOfMatches(ScanSettings.MATCH_NUM_MAX_ADVERTISEMENT)
            .build()
        return runCatching {
            scanner.startScan(null, settings, scanCallback)
            onDevicesChanged()
            null
        }.getOrElse { e ->
            "Ошибка сканирования: ${e.message ?: "проверьте разрешения"}"
        }
    }

    @SuppressLint("MissingPermission")
    fun stopScan() {
        if (!hasBlePermissions()) return
        runCatching {
            adapter?.bluetoothLeScanner?.stopScan(scanCallback)
        }
    }

    @SuppressLint("MissingPermission")
    fun connect(deviceAddress: String): String? {
        if (!hasBlePermissions()) return "Нет разрешения BLUETOOTH_CONNECT"
        val remote = runCatching { adapter?.getRemoteDevice(deviceAddress) }.getOrNull()
            ?: return "Устройство не найдено"

        disconnect(deviceAddress)

        return runCatching {
            Log.i("FlarisBLE", "connectGatt -> $deviceAddress")
            val discoveredUuidsRef = ArrayList<String>()
            val gatt = remote.connectGatt(
                context,
                false,
                object : BluetoothGattCallback() {
                    private fun finishSetup(gatt: BluetoothGatt) {
                        Log.i("FlarisBLE", "GATT ready -> $deviceAddress, services=$discoveredUuidsRef")
                        controller.notifyGattReady(deviceAddress, discoveredUuidsRef.toList())
                        flushOutbox()
                        onDevicesChanged()
                    }

                    override fun onConnectionStateChange(gatt: BluetoothGatt, status: Int, newState: Int) {
                        Log.i("FlarisBLE", "onConnectionStateChange addr=$deviceAddress status=$status state=$newState")
                        if (newState == BluetoothProfile.STATE_CONNECTED && status == BluetoothGatt.GATT_SUCCESS) {
                            // Strictly 1 GATT op in flight: discoverServices FIRST (never call requestMtu simultaneously!)
                            val ok = runCatching { gatt.discoverServices() }.getOrDefault(false)
                            Log.i("FlarisBLE", "discoverServices() -> $ok")
                        } else if (newState == BluetoothProfile.STATE_DISCONNECTED) {
                            resolvedWriteChars.remove(deviceAddress)
                            gatts.remove(deviceAddress)
                            writeInFlight.set(false)
                            runCatching { gatt.close() }
                            controller.notifyDeviceDisconnected(deviceAddress)
                            onDevicesChanged()
                        }
                    }

                    override fun onServicesDiscovered(gatt: BluetoothGatt, status: Int) {
                        Log.i("FlarisBLE", "onServicesDiscovered addr=$deviceAddress status=$status count=${gatt.services.size}")
                        if (status != BluetoothGatt.GATT_SUCCESS) return
                        discoveredUuidsRef.clear()
                        var bestChar: BluetoothGattCharacteristic? = null
                        var bestPriority = -1
                        var notifyChar: BluetoothGattCharacteristic? = null

                        for (svc in gatt.services) {
                            val svcStr = svc.uuid.toString().lowercase()
                            discoveredUuidsRef.add(svcStr)
                            for (ch in svc.characteristics) {
                                val chStr = ch.uuid.toString().lowercase()
                                val props = ch.properties
                                Log.i("FlarisBLE", "  svc=$svcStr ch=$chStr props=$props")

                                if ((props and BluetoothGattCharacteristic.PROPERTY_NOTIFY) != 0) {
                                    if (chStr.contains("0000ff02") || chStr.contains("0000ff22") ||
                                        chStr.contains("0000fff4") || chStr.contains("0000ffe2")
                                    ) {
                                        notifyChar = ch
                                    }
                                }

                                val writable = (props and (
                                    BluetoothGattCharacteristic.PROPERTY_WRITE or
                                        BluetoothGattCharacteristic.PROPERTY_WRITE_NO_RESPONSE
                                    )) != 0
                                if (!writable) continue
                                val priority = when {
                                    chStr.contains("0000ff01") -> 100
                                    chStr.contains("0000ff11") -> 98
                                    chStr.contains("0000fff3") -> 95
                                    chStr.contains("0000ffe1") -> 90
                                    chStr.contains("0000ffe9") -> 85
                                    svcStr.contains("0000ffff") || svcStr.contains("0000fe00") ||
                                        svcStr.contains("0000fff6") || svcStr.contains("0000fff0") ||
                                        svcStr.contains("0000ffe0") -> 70
                                    else -> 10
                                }
                                if (priority > bestPriority) {
                                    bestPriority = priority
                                    bestChar = ch
                                }
                            }
                        }

                        if (bestChar != null) {
                            resolvedWriteChars[deviceAddress] = bestChar
                            Log.i("FlarisBLE", "Resolved write char=${bestChar.uuid} priority=$bestPriority")
                        }

                        // Step 2: Enable notifications (wait for onDescriptorWrite), or move straight to requestMtu
                        val cccdStarted = if (notifyChar != null) {
                            runCatching {
                                gatt.setCharacteristicNotification(notifyChar, true)
                                val cccd = notifyChar.getDescriptor(CCCD_UUID)
                                if (cccd != null) {
                                    if (Build.VERSION.SDK_INT >= Build.VERSION_CODES.TIRAMISU) {
                                        gatt.writeDescriptor(cccd, BluetoothGattDescriptor.ENABLE_NOTIFICATION_VALUE) ==
                                            android.bluetooth.BluetoothStatusCodes.SUCCESS
                                    } else {
                                        @Suppress("DEPRECATION")
                                        cccd.value = BluetoothGattDescriptor.ENABLE_NOTIFICATION_VALUE
                                        @Suppress("DEPRECATION")
                                        gatt.writeDescriptor(cccd)
                                    }
                                } else false
                            }.getOrDefault(false)
                        } else false

                        if (!cccdStarted) {
                            val mtuStarted = runCatching { gatt.requestMtu(247) }.getOrDefault(false)
                            if (!mtuStarted) finishSetup(gatt)
                        }
                    }

                    override fun onDescriptorWrite(
                        gatt: BluetoothGatt,
                        descriptor: BluetoothGattDescriptor,
                        status: Int,
                    ) {
                        Log.i("FlarisBLE", "onDescriptorWrite status=$status -> requestMtu(247)")
                        val mtuStarted = runCatching { gatt.requestMtu(247) }.getOrDefault(false)
                        if (!mtuStarted) finishSetup(gatt)
                    }

                    override fun onMtuChanged(gatt: BluetoothGatt, mtu: Int, status: Int) {
                        Log.i("FlarisBLE", "onMtuChanged mtu=$mtu status=$status")
                        finishSetup(gatt)
                    }

                    override fun onCharacteristicWrite(
                        gatt: BluetoothGatt,
                        characteristic: BluetoothGattCharacteristic,
                        status: Int,
                    ) {
                        Log.d("FlarisBLE", "onCharacteristicWrite ch=${characteristic.uuid} status=$status")
                        writeInFlight.set(false)
                        pumpNextWrite()
                    }

                    override fun onCharacteristicChanged(
                        gatt: BluetoothGatt,
                        characteristic: BluetoothGattCharacteristic,
                        value: ByteArray,
                    ) {
                        val hex = value.joinToString(" ") { "%02X".format(it) }
                        Log.i("FlarisBLE", "RX <- $deviceAddress ch=${characteristic.uuid} [$hex]")
                    }
                },
                BluetoothDevice.TRANSPORT_LE,
            )
            if (gatt != null) {
                gatts[deviceAddress] = gatt
            }
            null
        }.getOrElse { e ->
            "Ошибка подключения: ${e.message}"
        }
    }

    @SuppressLint("MissingPermission")
    fun disconnect(deviceAddress: String) {
        resolvedWriteChars.remove(deviceAddress)
        gatts.remove(deviceAddress)?.let { gatt ->
            runCatching {
                gatt.disconnect()
                gatt.close()
            }
        }
    }

    @SuppressLint("MissingPermission")
    fun flushOutbox() {
        if (!hasBlePermissions()) return
        val writes: List<FfiGattWrite> = controller.drainPendingBleWrites()
        for (w in writes) {
            if (pendingWrites.size > 48) {
                pendingWrites.poll()
            }
            pendingWrites.offer(w)
        }
        pumpNextWrite()
    }

    @SuppressLint("MissingPermission")
    private fun pumpNextWrite() {
        val now = System.currentTimeMillis()
        // Safety release in case a peripheral didn't fire onCharacteristicWrite
        if (writeInFlight.get() && now - lastWriteDispatchMs > 75L) {
            writeInFlight.set(false)
        }
        if (!writeInFlight.compareAndSet(false, true)) return

        val next = pendingWrites.poll()
        if (next == null) {
            writeInFlight.set(false)
            return
        }

        val gatt = gatts[next.deviceId]
        val characteristic = resolvedWriteChars[next.deviceId]
            ?: gatt?.getService(UUID.fromString(next.serviceUuid))
                ?.getCharacteristic(UUID.fromString(next.characteristicUuid))

        if (gatt == null || characteristic == null) {
            writeInFlight.set(false)
            return
        }

        lastWriteDispatchMs = now
        val hex = next.payload.joinToString(" ") { "%02X".format(it) }
        Log.i("FlarisBLE", "TX -> ${next.deviceId} ch=${characteristic.uuid} [$hex]")
        val supportsNoResponse =
            (characteristic.properties and BluetoothGattCharacteristic.PROPERTY_WRITE_NO_RESPONSE) != 0
        val writeType = if (supportsNoResponse) {
            BluetoothGattCharacteristic.WRITE_TYPE_NO_RESPONSE
        } else {
            BluetoothGattCharacteristic.WRITE_TYPE_DEFAULT
        }

        val started = runCatching {
            if (Build.VERSION.SDK_INT >= Build.VERSION_CODES.TIRAMISU) {
                gatt.writeCharacteristic(characteristic, next.payload, writeType) ==
                    android.bluetooth.BluetoothStatusCodes.SUCCESS
            } else {
                @Suppress("DEPRECATION")
                characteristic.writeType = writeType
                @Suppress("DEPRECATION")
                characteristic.value = next.payload
                @Suppress("DEPRECATION")
                gatt.writeCharacteristic(characteristic)
            }
        }.getOrDefault(false)

        if (!started) {
            writeInFlight.set(false)
        }
    }
}

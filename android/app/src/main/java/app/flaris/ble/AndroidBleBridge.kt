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
import android.os.Handler
import android.os.Looper
import android.util.Log
import androidx.core.content.ContextCompat
import uniffi.flaris_ffi.FfiClock
import uniffi.flaris_ffi.FfiGattWrite
import uniffi.flaris_ffi.FlarisController
import java.util.ArrayDeque
import java.util.Calendar
import java.util.UUID
import java.util.concurrent.ConcurrentHashMap
import java.util.concurrent.atomic.AtomicBoolean

private val CCCD_UUID: UUID = UUID.fromString("00002902-0000-1000-8000-00805f9b34fb")

/** Builds an exact local wall-clock timestamp (respecting device timezone) for hardware RTC & timers. */
fun currentFfiClock(): FfiClock {
    val cal = Calendar.getInstance()
    val dow = when (cal.get(Calendar.DAY_OF_WEEK)) {
        Calendar.MONDAY -> 1
        Calendar.TUESDAY -> 2
        Calendar.WEDNESDAY -> 3
        Calendar.THURSDAY -> 4
        Calendar.FRIDAY -> 5
        Calendar.SATURDAY -> 6
        Calendar.SUNDAY -> 7
        else -> 1
    }
    return FfiClock(
        year = cal.get(Calendar.YEAR).toUShort(),
        month = (cal.get(Calendar.MONTH) + 1).toUByte(),
        day = cal.get(Calendar.DAY_OF_MONTH).toUByte(),
        hour = cal.get(Calendar.HOUR_OF_DAY).toUByte(),
        minute = cal.get(Calendar.MINUTE).toUByte(),
        second = cal.get(Calendar.SECOND).toUByte(),
        weekday1Mon = dow.toUByte(),
    )
}

/**
 * Multi-protocol Android BLE bridge with per-device inter-packet settle pacing:
 * - Supports Zengge (`ff01`/`ff11`), ELK-BLEDDM/BLEDOM/MELK (`fff3`/`ffe1`), Triones (`ffd9`),
 *   SP110E (`ffe1`), BJ_LED (`ee02`), and Govee BLE (`...2b11`).
 * - Honors `FfiGattWrite.delayAfterMs` (e.g. 300ms for ELK-BLEDDM) between consecutive GATT writes
 *   so multi-packet bursts (RTC sync + timer, effect + speed + brightness) are never dropped by slow MCUs.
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
    private val writeQueueLock = Any()
    private val pendingWrites = ArrayDeque<Pair<FfiGattWrite, Int>>()
    private val writeInFlight = AtomicBoolean(false)
    private val mainHandler = Handler(Looper.getMainLooper())

    @Volatile
    private var lastWriteDispatchMs = 0L

    @Volatile
    private var currentWriteDelayMs = 30L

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
                        val clock = currentFfiClock()
                        Log.i(
                            "FlarisBLE",
                            "GATT ready -> $deviceAddress, services=$discoveredUuidsRef, clock=${clock.hour}:${clock.minute}:${clock.second} wd=${clock.weekday1Mon}"
                        )
                        controller.notifyGattReady(deviceAddress, discoveredUuidsRef.toList(), clock)
                        flushOutbox()
                        onDevicesChanged()
                    }

                    override fun onConnectionStateChange(gatt: BluetoothGatt, status: Int, newState: Int) {
                        Log.i("FlarisBLE", "onConnectionStateChange addr=$deviceAddress status=$status state=$newState")
                        if (newState == BluetoothProfile.STATE_CONNECTED && status == BluetoothGatt.GATT_SUCCESS) {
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
                        var bestSvcUuid = ""
                        var notifyChar: BluetoothGattCharacteristic? = null
                        var notifyFallback: BluetoothGattCharacteristic? = null

                        for (svc in gatt.services) {
                            val svcStr = svc.uuid.toString().lowercase()
                            discoveredUuidsRef.add(svcStr)
                            for (ch in svc.characteristics) {
                                val chStr = ch.uuid.toString().lowercase()
                                val props = ch.properties
                                Log.i("FlarisBLE", "  svc=$svcStr ch=$chStr props=$props")

                                val writable = (props and (
                                    BluetoothGattCharacteristic.PROPERTY_WRITE or
                                        BluetoothGattCharacteristic.PROPERTY_WRITE_NO_RESPONSE
                                    )) != 0
                                if (!writable) continue
                                val priority = when {
                                    chStr.contains("0000ff01") -> 100
                                    chStr.contains("0000ff11") -> 98
                                    chStr.contains("0000fff3") -> 95
                                    chStr.contains("0a0b0c0d2b11") -> 94 // Govee
                                    chStr.contains("0000ffd9") -> 92     // Triones
                                    chStr.contains("0000ee02") -> 91     // BJ_LED
                                    chStr.contains("0000ffe1") -> 90     // SP110E / Alt ELK
                                    chStr.contains("0000ffe9") -> 85
                                    svcStr.contains("0000ffff") || svcStr.contains("0000fe00") ||
                                        svcStr.contains("0000fff6") || svcStr.contains("0000fff0") ||
                                        svcStr.contains("0000ffe0") || svcStr.contains("0000ffd5") ||
                                        svcStr.contains("0000ee01") -> 70
                                    else -> 10
                                }
                                if (priority > bestPriority) {
                                    bestPriority = priority
                                    bestChar = ch
                                    bestSvcUuid = svcStr
                                }
                            }
                        }

                        // Pick notify characteristic from the SAME service as bestChar (e.g. ff02 for ff01, fff4 for fff3)
                        for (svc in gatt.services) {
                            val svcStr = svc.uuid.toString().lowercase()
                            for (ch in svc.characteristics) {
                                val chStr = ch.uuid.toString().lowercase()
                                val props = ch.properties
                                if ((props and BluetoothGattCharacteristic.PROPERTY_NOTIFY) != 0) {
                                    if (svcStr == bestSvcUuid) {
                                        if (chStr.contains("0000ff02") || chStr.contains("0000ff22") ||
                                            chStr.contains("0000fff4") || chStr.contains("0000ffe2") ||
                                            chStr.contains("0000ffd4") || chStr.contains("0a0b0c0d2b10")
                                        ) {
                                            notifyChar = ch
                                        }
                                    } else if (notifyFallback == null && (
                                            chStr.contains("0000ff02") || chStr.contains("0000fff4")
                                            )
                                    ) {
                                        notifyFallback = ch
                                    }
                                }
                            }
                        }
                        if (notifyChar == null) notifyChar = notifyFallback

                        if (bestChar != null) {
                            resolvedWriteChars[deviceAddress] = bestChar
                            Log.i("FlarisBLE", "Resolved write char=${bestChar.uuid} notify=${notifyChar?.uuid} priority=$bestPriority")
                        }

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
                        Log.d("FlarisBLE", "onCharacteristicWrite ch=${characteristic.uuid} status=$status settle=${currentWriteDelayMs}ms")
                        val waitMs = currentWriteDelayMs.coerceAtLeast(15L)
                        mainHandler.postDelayed({
                            writeInFlight.set(false)
                            pumpNextWrite()
                        }, waitMs)
                    }

                    override fun onCharacteristicChanged(
                        gatt: BluetoothGatt,
                        characteristic: BluetoothGattCharacteristic,
                        value: ByteArray,
                    ) {
                        val hex = value.joinToString(" ") { "%02X".format(it) }
                        Log.i("FlarisBLE", "RX <- $deviceAddress ch=${characteristic.uuid} [$hex]")
                        if (controller.ingestBleNotification(deviceAddress, value)) {
                            Log.i("FlarisBLE", "Synced physical state from RX <- $deviceAddress")
                            onDevicesChanged()
                        }
                    }

                    @Suppress("DEPRECATION")
                    @Deprecated("Deprecated in Android 13")
                    override fun onCharacteristicChanged(
                        gatt: BluetoothGatt,
                        characteristic: BluetoothGattCharacteristic,
                    ) {
                        if (Build.VERSION.SDK_INT < Build.VERSION_CODES.TIRAMISU) {
                            val value = characteristic.value ?: return
                            val hex = value.joinToString(" ") { "%02X".format(it) }
                            Log.i("FlarisBLE", "RX <- $deviceAddress ch=${characteristic.uuid} [$hex]")
                            if (controller.ingestBleNotification(deviceAddress, value)) {
                                onDevicesChanged()
                            }
                        }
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
        if (writes.isNotEmpty()) {
            synchronized(writeQueueLock) {
                for (w in writes) {
                    if (w.coalesceKey.isNotEmpty()) {
                        val iter = pendingWrites.iterator()
                        while (iter.hasNext()) {
                            val existing = iter.next().first
                            val sameDevice = existing.deviceId == w.deviceId
                            val replace = sameDevice && (
                                existing.coalesceKey == w.coalesceKey ||
                                    (w.coalesceKey == "scene" && existing.coalesceKey == "speed")
                                )
                            if (replace) iter.remove()
                        }
                    }
                    if (pendingWrites.size > 48) {
                        pendingWrites.removeFirst()
                    }
                    pendingWrites.addLast(w to 0)
                }
            }
        }
        pumpNextWrite()
    }

    @SuppressLint("MissingPermission")
    private fun pumpNextWrite() {
        val now = System.currentTimeMillis()
        val watchdogMs = currentWriteDelayMs + 250L
        if (writeInFlight.get() && now - lastWriteDispatchMs > watchdogMs) {
            writeInFlight.set(false)
        }
        if (!writeInFlight.compareAndSet(false, true)) return

        val entry = synchronized(writeQueueLock) {
            if (pendingWrites.isEmpty()) null else pendingWrites.removeFirst()
        }
        if (entry == null) {
            writeInFlight.set(false)
            return
        }
        val (next, attempt) = entry

        val gatt = gatts[next.deviceId]
        val characteristic = resolvedWriteChars[next.deviceId]
            ?: gatt?.getService(UUID.fromString(next.serviceUuid))
                ?.getCharacteristic(UUID.fromString(next.characteristicUuid))

        if (gatt == null || characteristic == null) {
            writeInFlight.set(false)
            pumpNextWrite()
            return
        }

        val settleMs = next.delayAfterMs.toLong().coerceIn(20L, 600L)
        currentWriteDelayMs = settleMs
        lastWriteDispatchMs = now

        val hex = next.payload.joinToString(" ") { "%02X".format(it) }
        Log.i("FlarisBLE", "TX -> ${next.deviceId} ch=${characteristic.uuid} settle=${settleMs}ms key=${next.coalesceKey} [$hex]")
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
            Log.w("FlarisBLE", "GATT write busy/failed for ${next.deviceId} (attempt ${attempt + 1}/4)")
            if (attempt < 3) {
                synchronized(writeQueueLock) {
                    pendingWrites.addFirst(next to (attempt + 1))
                }
                mainHandler.postDelayed({
                    writeInFlight.set(false)
                    pumpNextWrite()
                }, 65L)
            } else {
                writeInFlight.set(false)
                pumpNextWrite()
            }
        }
    }
}

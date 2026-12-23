package app.flaris

import android.app.Application
import androidx.compose.runtime.Immutable
import androidx.compose.runtime.State
import androidx.compose.runtime.mutableStateOf
import androidx.compose.ui.graphics.Color
import androidx.lifecycle.AndroidViewModel
import androidx.lifecycle.viewModelScope
import app.flaris.ble.AndroidBleBridge
import kotlinx.coroutines.Dispatchers
import kotlinx.coroutines.delay
import kotlinx.coroutines.flow.MutableStateFlow
import kotlinx.coroutines.flow.StateFlow
import kotlinx.coroutines.flow.asStateFlow
import kotlinx.coroutines.flow.update
import kotlinx.coroutines.isActive
import kotlinx.coroutines.launch
import uniffi.flaris_ffi.FfiCustomScene
import uniffi.flaris_ffi.FfiDevice
import uniffi.flaris_ffi.FfiFirmwareScene
import uniffi.flaris_ffi.FfiScheduleRule
import uniffi.flaris_ffi.FfiSettings
import uniffi.flaris_ffi.FlarisController

@Immutable
data class FlarisUiState(
    val devices: List<FfiDevice> = emptyList(),
    val activeDeviceId: String = "",
    val firmwareScenes: List<FfiFirmwareScene> = emptyList(),
    val customScenes: List<FfiCustomScene> = emptyList(),
    val schedules: List<FfiScheduleRule> = emptyList(),
    val settings: FfiSettings = FfiSettings(
        themeMode = "system",
        accentPalette = "system_dynamic",
        syncAccentWithStrip = false,
        frostedGlassEnabled = false,
        gamma = 2.2f,
        recentColorsArgb = emptyList(),
        icType = 5u,
        colorOrder = "rgb",
        ledsPerSegment = 148u,
        segmentCount = 1u,
        language = "system",
    ),
    val paintPixels: List<UInt> = List(30) { 0xFFFF4D79u },
    val paintMotion: Int = 0,
    val paintSpeedPct: Int = 80,
    val dominantStripColor: Color = Color(0xFFFF4D79),
    val activeSceneKey: String = "zg_game",
    val sceneSpeedPct: Int = 75,
    val sceneDirection: Int = 1,
    val customEffectPalette: List<UInt> = emptyList(),
    val brightness: Int = 230,
    val selectedColorArgb: UInt = 0xFFFF4D79u,
    val cctKelvin: Int = 4000,
    val isScanning: Boolean = false,
    val bleError: String? = null,
    val hasBlePermissions: Boolean = false,
    val isBluetoothEnabled: Boolean = true,
    val sleepTimerRemainingSec: Int = 0,
)

class FlarisViewModel(application: Application) : AndroidViewModel(application) {
    val controller: FlarisController = FlarisController(application.filesDir.absolutePath)
    private val bleBridge: AndroidBleBridge

    private val _uiState = MutableStateFlow(FlarisUiState())
    val uiState: StateFlow<FlarisUiState> = _uiState.asStateFlow()

    // Draw-phase visualizer state (local preview only, ZERO BLE streaming overhead!)
    private val _livePixels = mutableStateOf<List<UInt>>(List(30) { 0xFFFF4D79u })
    val livePixels: State<List<UInt>> = _livePixels

    init {
        bleBridge = AndroidBleBridge(
            context = application.applicationContext,
            controller = controller,
            onDevicesChanged = { refreshDevices() }
        )
        refreshAll()

        // Lightweight local preview loop + outbox flush (NO BLE frame spamming!)
        viewModelScope.launch(Dispatchers.Default) {
            val startMs = System.currentTimeMillis()
            var tick = 0
            while (isActive) {
                val elapsed = (System.currentTimeMillis() - startMs) / 1000f
                _livePixels.value = controller.renderLiveFrame(30u, elapsed)
                bleBridge.flushOutbox()

                if (tick % 16 == 0 && _uiState.value.settings.syncAccentWithStrip) {
                    val dom = Color(controller.dominantStripColor(elapsed).toInt())
                    _uiState.update { it.copy(dominantStripColor = dom) }
                }
                if (tick % 20 == 0 && _uiState.value.sleepTimerRemainingSec > 0) {
                    val rem = controller.tickSleep(1u).toInt()
                    _uiState.update { it.copy(sleepTimerRemainingSec = rem) }
                    if (rem == 0) refreshDevices()
                }
                tick++
                delay(50)
            }
        }
    }

    fun requiredBlePermissions(): Array<String> = bleBridge.requiredPermissions()

    fun onPermissionsResult() {
        val granted = bleBridge.hasBlePermissions()
        val btOn = bleBridge.isBluetoothEnabled()
        _uiState.update {
            it.copy(
                hasBlePermissions = granted,
                isBluetoothEnabled = btOn,
                bleError = if (granted) null else "Предоставьте доступ к Bluetooth для поиска лент",
            )
        }
        if (granted && btOn) startScan()
    }

    fun refreshAll() {
        val devices = controller.listDevices()
        val activeId = controller.activeDeviceId()
        val fwScenes = controller.listFirmwareScenes()
        val scenes = controller.listCustomScenes()
        val schedules = controller.listSchedules()
        val settings = controller.getSettings()
        val paint = controller.paintPixels()
        _livePixels.value = controller.renderLiveFrame(30u, 0f)
        val dom = Color(controller.dominantStripColor(0f).toInt())

        _uiState.update {
            it.copy(
                devices = devices,
                activeDeviceId = activeId,
                firmwareScenes = fwScenes,
                customScenes = scenes,
                schedules = schedules,
                settings = settings,
                paintPixels = paint,
                dominantStripColor = dom,
                hasBlePermissions = bleBridge.hasBlePermissions(),
                isBluetoothEnabled = bleBridge.isBluetoothEnabled(),
            )
        }
    }

    private fun refreshDevices() {
        _uiState.update {
            it.copy(
                devices = controller.listDevices(),
                activeDeviceId = controller.activeDeviceId(),
                hasBlePermissions = bleBridge.hasBlePermissions(),
                isBluetoothEnabled = bleBridge.isBluetoothEnabled(),
            )
        }
    }

    fun startScan() {
        val err = bleBridge.startScan()
        if (err != null) {
            _uiState.update {
                it.copy(
                    isScanning = false,
                    bleError = err,
                    hasBlePermissions = bleBridge.hasBlePermissions(),
                    isBluetoothEnabled = bleBridge.isBluetoothEnabled(),
                )
            }
            return
        }
        _uiState.update { it.copy(isScanning = true, bleError = null) }
        viewModelScope.launch {
            delay(15000)
            bleBridge.stopScan()
            _uiState.update { it.copy(isScanning = false) }
            refreshDevices()
        }
    }

    fun stopScan() {
        bleBridge.stopScan()
        _uiState.update { it.copy(isScanning = false) }
    }

    fun selectDevice(deviceId: String) {
        controller.selectDevice(deviceId)
        _uiState.update {
            it.copy(
                devices = controller.listDevices(),
                activeDeviceId = controller.activeDeviceId(),
                settings = controller.getSettings(),
            )
        }
    }

    fun toggleConnect(device: FfiDevice) {
        if (device.state == "connected" || device.state == "connecting") {
            controller.disconnectDevice(device.id)
            bleBridge.disconnect(device.id)
            refreshDevices()
        } else {
            bleBridge.stopScan()
            _uiState.update { it.copy(isScanning = false) }
            controller.connectDevice(device.id)
            val err = bleBridge.connect(device.id)
            _uiState.update { it.copy(bleError = err) }
            refreshDevices()
        }
    }

    fun toggleDevicePower(deviceId: String, on: Boolean) {
        controller.setDevicePower(deviceId, on)
        bleBridge.flushOutbox()
        refreshDevices()
    }

    fun renameDevice(deviceId: String, newName: String) {
        if (newName.isBlank()) return
        controller.renameDevice(deviceId, newName.trim())
        refreshDevices()
    }

    /** Live color change while dragging (saveRecent=false -> zero recent-colors spam!) */
    fun setSolidColor(argb: UInt, saveRecent: Boolean = true) {
        val b = _uiState.value.brightness.coerceIn(0, 255).toUByte()
        val activeWasOff = _uiState.value.devices.any { it.id == _uiState.value.activeDeviceId && !it.powerOn }
        controller.setSolidColor(argb, b, saveRecent)
        bleBridge.flushOutbox()
        val updatedDevices = if (activeWasOff || saveRecent) controller.listDevices() else null
        _uiState.update {
            it.copy(
                devices = updatedDevices ?: it.devices,
                selectedColorArgb = argb,
                dominantStripColor = Color(argb.toInt()),
                settings = if (saveRecent) controller.getSettings() else it.settings,
            )
        }
    }

    /** Called once when finger lifts from the color wheel */
    fun commitRecentColor(argb: UInt) {
        controller.commitRecentColor(argb)
        _uiState.update { it.copy(settings = controller.getSettings()) }
    }

    fun clearRecentColors() {
        controller.clearRecentColors()
        _uiState.update { it.copy(settings = controller.getSettings()) }
    }

    fun setCct(kelvin: Int) {
        val k = kelvin.coerceIn(2700, 6500).toUShort()
        val b = _uiState.value.brightness.coerceIn(0, 255).toUByte()
        val activeWasOff = _uiState.value.devices.any { it.id == _uiState.value.activeDeviceId && !it.powerOn }
        controller.setCct(k, b)
        bleBridge.flushOutbox()
        val updatedDevices = if (activeWasOff) controller.listDevices() else null
        _uiState.update { it.copy(devices = updatedDevices ?: it.devices, cctKelvin = kelvin) }
    }

    fun setBrightness(brightness: Int) {
        val b = brightness.coerceIn(0, 255)
        val activeWasOff = _uiState.value.devices.any { it.id == _uiState.value.activeDeviceId && !it.powerOn }
        controller.setBrightness(b.toUByte())
        bleBridge.flushOutbox()
        val updatedDevices = if (activeWasOff) controller.listDevices() else null
        _uiState.update { it.copy(devices = updatedDevices ?: it.devices, brightness = b) }
    }

    fun paintStroke(index: Int, argb: UInt, isEraser: Boolean, mirror: Boolean, brushRadius: Int) {
        val activeWasOff = _uiState.value.devices.any { it.id == _uiState.value.activeDeviceId && !it.powerOn }
        val updated = controller.paintStroke(
            index = index.coerceAtLeast(0).toUInt(),
            argb = argb,
            isEraser = isEraser,
            mirror = mirror,
            brushRadius = brushRadius.coerceIn(1, 4).toUInt()
        )
        bleBridge.flushOutbox()
        val updatedDevices = if (activeWasOff && !isEraser) controller.listDevices() else null
        _uiState.update { it.copy(devices = updatedDevices ?: it.devices, paintPixels = updated) }
    }

    fun setPaintMotion(motion: Int, speedPct: Int = _uiState.value.paintSpeedPct) {
        val spd = speedPct.coerceIn(1, 100)
        controller.setPaintMotion(motion.toUByte(), spd.toUByte())
        bleBridge.flushOutbox()
        _uiState.update { it.copy(devices = controller.listDevices(), paintMotion = motion, paintSpeedPct = spd) }
    }

    fun paintFillGradient(startArgb: UInt, endArgb: UInt) {
        val updated = controller.paintFillGradient(startArgb, endArgb)
        bleBridge.flushOutbox()
        _uiState.update { it.copy(devices = controller.listDevices(), paintPixels = updated) }
    }

    fun paintUndo() {
        val updated = controller.paintUndo()
        bleBridge.flushOutbox()
        _uiState.update { it.copy(devices = controller.listDevices(), paintPixels = updated) }
    }

    fun paintClear() {
        val updated = controller.paintClear()
        bleBridge.flushOutbox()
        _uiState.update { it.copy(paintPixels = updated) }
    }

    /** Plays a native Zengge firmware scene (`0xE1 0x01`) directly on the strip MCU! */
    fun playFirmwareScene(
        sceneKey: String,
        speedPct: Int = _uiState.value.sceneSpeedPct,
        direction: Int = _uiState.value.sceneDirection,
        customPalette: List<UInt> = _uiState.value.customEffectPalette,
    ) {
        val b = _uiState.value.brightness.coerceIn(0, 255).toUByte()
        val spd = speedPct.coerceIn(1, 100)
        controller.playFirmwareScene(
            sceneKey = sceneKey,
            speedPct = spd.toUByte(),
            brightness = b,
            direction = direction.coerceIn(0, 4).toUByte(),
            customPaletteArgb = customPalette,
        )
        bleBridge.flushOutbox()
        _uiState.update {
            it.copy(
                devices = controller.listDevices(),
                activeSceneKey = sceneKey,
                sceneSpeedPct = spd,
                sceneDirection = direction,
                customEffectPalette = customPalette,
            )
        }
    }

    fun setCustomEffectPalette(palette: List<UInt>) {
        val s = _uiState.value
        playFirmwareScene(s.activeSceneKey, s.sceneSpeedPct, s.sceneDirection, palette)
    }

    fun saveCustomScene(name: String, mood: String, speed: Float, direction: String, colors: List<UInt>) {
        if (name.isBlank()) return
        val b = _uiState.value.brightness.coerceIn(0, 255).toUByte()
        controller.saveCustomScene(name.trim(), mood, speed, b, direction, colors)
        _uiState.update { it.copy(customScenes = controller.listCustomScenes()) }
    }

    fun duplicateScene(sceneId: String) {
        controller.duplicateCustomScene(sceneId)
        _uiState.update { it.copy(customScenes = controller.listCustomScenes()) }
    }

    fun deleteCustomScene(sceneId: String) {
        controller.deleteCustomScene(sceneId)
        _uiState.update { it.copy(customScenes = controller.listCustomScenes()) }
    }

    fun playCustomScene(sceneId: String) {
        controller.playCustomScene(sceneId)
        bleBridge.flushOutbox()
        _uiState.update { it.copy(devices = controller.listDevices(), activeSceneKey = sceneId) }
    }

    fun addSchedule(
        name: String,
        hour: Int,
        minute: Int,
        weekdaysMask: Int,
        actionKind: String,
        colorArgb: UInt,
        durationMinutes: Int,
    ) {
        controller.addSchedule(
            name = name.ifBlank { "Расписание" },
            hour = hour.coerceIn(0, 23).toUByte(),
            minute = minute.coerceIn(0, 59).toUByte(),
            weekdaysMask = weekdaysMask.toUByte(),
            actionKind = actionKind,
            colorArgb = colorArgb,
            durationMinutes = durationMinutes.toUShort(),
        )
        _uiState.update { it.copy(schedules = controller.listSchedules()) }
    }

    fun toggleSchedule(scheduleId: String, enabled: Boolean) {
        controller.toggleSchedule(scheduleId, enabled)
        _uiState.update { it.copy(schedules = controller.listSchedules()) }
    }

    fun deleteSchedule(scheduleId: String) {
        controller.deleteSchedule(scheduleId)
        _uiState.update { it.copy(schedules = controller.listSchedules()) }
    }

    fun startSleepTimer(minutes: Int) {
        controller.startSleepTimer(minutes.toUInt(), 60u)
        _uiState.update { it.copy(sleepTimerRemainingSec = minutes * 60) }
    }

    fun cancelSleepTimer() {
        controller.cancelSleepTimer()
        _uiState.update { it.copy(sleepTimerRemainingSec = 0) }
    }

    fun updateSettings(transform: (FfiSettings) -> FfiSettings) {
        val next = transform(_uiState.value.settings)
        controller.updateSettings(next)
        _uiState.update { it.copy(settings = controller.getSettings()) }
    }

    fun applyStripHardwareConfig(icType: Int, colorOrder: String, ledsPerSegment: Int, segmentCount: Int) {
        controller.applyStripHardwareConfig(
            icType = icType.coerceIn(0, 15).toUByte(),
            colorOrder = colorOrder,
            ledsPerSegment = ledsPerSegment.coerceIn(1, 1024).toUShort(),
            segmentCount = segmentCount.coerceIn(1, 32).toUByte(),
        )
        bleBridge.flushOutbox()
        _uiState.update { it.copy(settings = controller.getSettings()) }
        refreshDevices()
    }
}

use std::collections::HashMap;
use std::sync::{Arc, Mutex};
use std::time::{SystemTime, UNIX_EPOCH};

use flaris_ble::{BleError, BleTransport, DeviceManager, DiscoveredPeripheral, GattWrite};
use flaris_core::{
    AccentPalette, AppSettings, BuiltInEffectKind, ColorOrder, ConnectionState, CustomScene,
    DeviceGroup, DeviceInfo, DeviceProfile, EffectDirection, EffectMood, GammaTable, LocalClock,
    PlaybackMode, ProtocolKind, Rgb, SceneKeyframe, ScheduleAction, ScheduleRule, SleepTimer,
    StripHardwareConfig, ThemeMode, WeekdayMask,
};
use flaris_engine::{built_in_catalog, render_playback_mode, PaintCanvas, PaintTool};
use flaris_scheduler::{matching_rules, tick_sleep_timer};
use flaris_storage::{LocalStore, PersistedState};

uniffi::setup_scaffolding!();

/// Real BLE outbox transport: queues GATT writes for Android's `BluetoothGatt` bridge.
struct RealBleOutboxTransport {
    outbox: Mutex<Vec<FfiGattWrite>>,
}

impl RealBleOutboxTransport {
    fn new() -> Self {
        Self {
            outbox: Mutex::new(Vec::new()),
        }
    }

    fn drain_outbox(&self) -> Vec<FfiGattWrite> {
        std::mem::take(&mut *self.outbox.lock().unwrap())
    }
}

impl BleTransport for RealBleOutboxTransport {
    fn scan(&self) -> Result<Vec<DiscoveredPeripheral>, BleError> {
        Ok(Vec::new())
    }

    fn connect(&self, _device_id: &str) -> Result<(), BleError> {
        Ok(())
    }

    fn disconnect(&self, _device_id: &str) -> Result<(), BleError> {
        Ok(())
    }

    fn write_characteristic(&self, write: GattWrite) -> Result<(), BleError> {
        let mut q = self.outbox.lock().unwrap();
        if q.len() > 128 {
            q.drain(0..64);
        }
        q.push(FfiGattWrite {
            device_id: write.device_id,
            service_uuid: write.service_uuid,
            characteristic_uuid: write.characteristic_uuid,
            payload: write.payload,
            delay_after_ms: write.delay_after_ms,
            coalesce_key: write.coalesce_key,
        });
        Ok(())
    }
}

#[derive(Debug, Clone, uniffi::Record)]
pub struct FfiClock {
    pub year: u16,
    pub month: u8,
    pub day: u8,
    pub hour: u8,
    pub minute: u8,
    pub second: u8,
    pub weekday_1_mon: u8,
}

impl From<FfiClock> for LocalClock {
    fn from(c: FfiClock) -> Self {
        Self {
            year: c.year,
            month: c.month,
            day: c.day,
            hour: c.hour,
            minute: c.minute,
            second: c.second,
            weekday_1_mon: c.weekday_1_mon,
        }
    }
}

#[derive(Debug, Clone, uniffi::Record)]
pub struct FfiGattWrite {
    pub device_id: String,
    pub service_uuid: String,
    pub characteristic_uuid: String,
    pub payload: Vec<u8>,
    pub delay_after_ms: u32,
    pub coalesce_key: String,
}

#[derive(Debug, Clone, uniffi::Record)]
pub struct FfiDevice {
    pub id: String,
    pub name: String,
    pub advertised_name: String,
    pub protocol: String,
    pub supports_rgb: bool,
    pub supports_cct: bool,
    pub supports_addressable: bool,
    pub supports_firmware_effects: bool,
    pub supports_effect_speed: bool,
    pub supports_scene_custom_palette: bool,
    pub supports_scene_direction: bool,
    pub supports_ic_config: bool,
    pub supports_color_order: bool,
    pub supports_hardware_schedule: bool,
    pub hardware_schedule_slots: u8,
    pub supports_hardware_sunrise: bool,
    pub command_settle_ms: u16,
    pub state: String,
    pub rssi: i16,
    pub power_on: bool,
    pub brightness: u8,
    pub color_argb: u32,
    pub pixel_count: u16,
    pub group_id: Option<String>,
}

#[derive(Debug, Clone, uniffi::Record)]
pub struct FfiDeviceSession {
    pub device_id: String,
    pub active_scene_key: String,
    pub selected_color_argb: u32,
    pub brightness: u8,
    pub cct_kelvin: u16,
    pub scene_speed_pct: u8,
    pub scene_direction: u8,
    pub custom_palette_argb: Vec<u32>,
    pub paint_pixels: Vec<u32>,
    pub paint_motion: u8,
    pub paint_speed_pct: u8,
    pub sleep_timer_remaining_sec: u32,
    pub sleep_timer_off_time: String,
    pub rtc_synced: bool,
}

#[derive(Debug, Clone, uniffi::Record)]
pub struct FfiGroup {
    pub id: String,
    pub name: String,
    pub room_icon: String,
    pub device_ids: Vec<String>,
}

#[derive(Debug, Clone, uniffi::Record)]
pub struct FfiFirmwareScene {
    pub id: u8,
    pub key: String,
    pub name: String,
    pub name_en: String,
    pub category: String,
    pub default_speed: u8,
    pub preview_style: String,
    pub preview_argb: Vec<u32>,
}

#[derive(Debug, Clone, uniffi::Record)]
pub struct FfiEffect {
    pub id: String,
    pub name: String,
    pub description: String,
    pub mood: String,
    pub preview_argb: Vec<u32>,
    pub default_speed: f32,
}

#[derive(Debug, Clone, uniffi::Record)]
pub struct FfiCustomScene {
    pub id: String,
    pub name: String,
    pub mood: String,
    pub speed: f32,
    pub brightness: u8,
    pub direction: String,
    pub colors_argb: Vec<u32>,
}

#[derive(Debug, Clone, uniffi::Record)]
pub struct FfiScheduleRule {
    pub id: String,
    pub name: String,
    pub enabled: bool,
    pub target_id: String,
    pub hour: u8,
    pub minute: u8,
    pub weekdays_mask: u8,
    pub action_kind: String,
    pub color_argb: u32,
    pub duration_minutes: u16,
}

#[derive(Debug, Clone, uniffi::Record)]
pub struct FfiSettings {
    pub theme_mode: String,
    pub accent_palette: String,
    pub sync_accent_with_strip: bool,
    pub frosted_glass_enabled: bool,
    pub gamma: f32,
    pub recent_colors_argb: Vec<u32>,
    pub ic_type: u8,
    pub color_order: String,
    pub leds_per_segment: u16,
    pub segment_count: u8,
    pub language: String,
}

fn rgb_to_argb(c: Rgb) -> u32 {
    0xFF00_0000 | c.to_hex()
}

fn argb_to_rgb(argb: u32) -> Rgb {
    Rgb::from_hex(argb & 0x00FF_FFFF)
}

fn state_str(s: ConnectionState) -> String {
    match s {
        ConnectionState::Disconnected => "disconnected".into(),
        ConnectionState::Connecting => "connecting".into(),
        ConnectionState::Connected => "connected".into(),
        ConnectionState::Reconnecting => "reconnecting".into(),
    }
}

fn mood_str(m: EffectMood) -> String {
    match m {
        EffectMood::All => "all".into(),
        EffectMood::Motion => "motion".into(),
        EffectMood::Rhythm => "rhythm".into(),
        EffectMood::Nature => "nature".into(),
        EffectMood::Calm => "calm".into(),
        EffectMood::Vibrant => "vibrant".into(),
        EffectMood::Cyber => "cyber".into(),
    }
}

fn parse_mood(s: &str) -> EffectMood {
    match s {
        "motion" => EffectMood::Motion,
        "rhythm" => EffectMood::Rhythm,
        "nature" => EffectMood::Nature,
        "calm" => EffectMood::Calm,
        "vibrant" => EffectMood::Vibrant,
        "cyber" => EffectMood::Cyber,
        _ => EffectMood::All,
    }
}

fn direction_str(d: EffectDirection) -> String {
    match d {
        EffectDirection::Forward => "forward".into(),
        EffectDirection::Reverse => "reverse".into(),
        EffectDirection::CenterOut => "center_out".into(),
        EffectDirection::PingPong => "ping_pong".into(),
    }
}

fn parse_direction(s: &str) -> EffectDirection {
    match s {
        "reverse" => EffectDirection::Reverse,
        "center_out" => EffectDirection::CenterOut,
        "ping_pong" => EffectDirection::PingPong,
        _ => EffectDirection::Forward,
    }
}

fn preview_kind_for_style(style: &str) -> BuiltInEffectKind {
    match style {
        "jump" => BuiltInEffectKind::ColorJump7,
        "breathe" => BuiltInEffectKind::BreathingPulse,
        "strobe" => BuiltInEffectKind::StrobeFlash,
        "chase" => BuiltInEffectKind::TheaterChase,
        _ => BuiltInEffectKind::GradientWave,
    }
}

fn parse_effect_kind(id: &str) -> BuiltInEffectKind {
    built_in_catalog()
        .into_iter()
        .find(|e| e.id == id)
        .map(|e| e.kind)
        .unwrap_or(BuiltInEffectKind::KnightRiderScanner)
}

fn to_ffi_device(d: &DeviceInfo) -> FfiDevice {
    let cap = d.capabilities;
    FfiDevice {
        id: d.id.clone(),
        name: d.name.clone(),
        advertised_name: d.advertised_name.clone(),
        protocol: d.protocol.display_label().to_string(),
        supports_rgb: cap.supports_rgb,
        supports_cct: cap.supports_cct,
        supports_addressable: cap.supports_addressable,
        supports_firmware_effects: cap.supports_firmware_effects,
        supports_effect_speed: cap.supports_effect_speed,
        supports_scene_custom_palette: cap.supports_scene_custom_palette,
        supports_scene_direction: cap.supports_scene_direction,
        supports_ic_config: cap.supports_ic_config,
        supports_color_order: cap.supports_color_order,
        supports_hardware_schedule: cap.supports_hardware_schedule,
        hardware_schedule_slots: cap.hardware_schedule_slots,
        supports_hardware_sunrise: cap.supports_hardware_sunrise,
        command_settle_ms: cap.command_settle_ms,
        state: state_str(d.state),
        rssi: d.rssi,
        power_on: d.power_on,
        brightness: d.brightness,
        color_argb: rgb_to_argb(d.current_color),
        pixel_count: d.pixel_count,
        group_id: d.group_id.clone(),
    }
}

/// Independent runtime session state for ONE connected LED strip.
/// Reset to neutral/zeroed defaults on every fresh connection so strips never bleed settings into each other.
struct DeviceSession {
    active_scene_key: String,
    mode: Option<PlaybackMode>,
    selected_color: Rgb,
    brightness: u8,
    cct_kelvin: u16,
    scene_speed_pct: u8,
    scene_direction: u8,
    custom_palette: Vec<Rgb>,
    paint: PaintCanvas,
    paint_motion: u8,
    paint_speed: u8,
    sleep_timer: Option<SleepTimer>,
    sleep_base_brightness: u8,
    rtc_synced: bool,
}

impl DeviceSession {
    fn clean() -> Self {
        let mut paint = PaintCanvas::new(30);
        paint.clear();
        Self {
            active_scene_key: String::new(),
            mode: None,
            selected_color: Rgb::WHITE,
            brightness: 255,
            cct_kelvin: 4000,
            scene_speed_pct: 60,
            scene_direction: 1,
            custom_palette: Vec::new(),
            paint,
            paint_motion: 0,
            paint_speed: 60,
            sleep_timer: None,
            sleep_base_brightness: 255,
            rtc_synced: false,
        }
    }

    fn to_ffi(&self, device_id: &str) -> FfiDeviceSession {
        let (rem_sec, off_label) = match &self.sleep_timer {
            Some(t) => {
                let lbl = t
                    .hardware_off_clock
                    .map(|c| format!("{:02}:{:02}", c.hour, c.minute))
                    .unwrap_or_default();
                (t.remaining_seconds, lbl)
            }
            None => (0, String::new()),
        };
        FfiDeviceSession {
            device_id: device_id.to_string(),
            active_scene_key: self.active_scene_key.clone(),
            selected_color_argb: rgb_to_argb(self.selected_color),
            brightness: self.brightness,
            cct_kelvin: self.cct_kelvin,
            scene_speed_pct: self.scene_speed_pct,
            scene_direction: self.scene_direction,
            custom_palette_argb: self.custom_palette.iter().copied().map(rgb_to_argb).collect(),
            paint_pixels: self.paint.pixels().iter().copied().map(rgb_to_argb).collect(),
            paint_motion: self.paint_motion,
            paint_speed_pct: self.paint_speed,
            sleep_timer_remaining_sec: rem_sec,
            sleep_timer_off_time: off_label,
            rtc_synced: self.rtc_synced,
        }
    }
}

struct EngineInner {
    store: LocalStore,
    state: PersistedState,
    ble: DeviceManager,
    transport: Arc<RealBleOutboxTransport>,
    active_device_id: String,
    sessions: HashMap<String, DeviceSession>,
    last_software_schedule_minute: Option<(u16, u8, u8, u8, u8)>,
}

fn next_unique_id(prefix: &str) -> String {
    let nanos = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|d| d.as_nanos())
        .unwrap_or(0);
    format!("{}:{}", prefix, nanos)
}

impl EngineInner {
    fn persist(&self) {
        let _ = self.store.save(&self.state);
    }

    fn protocol_of(&self, id: &str) -> ProtocolKind {
        self.ble
            .get_device(id)
            .map(|d| d.protocol)
            .unwrap_or(ProtocolKind::Unknown)
    }

    fn ensure_profile_mut(&mut self, id: &str) -> &mut DeviceProfile {
        let proto = self.protocol_of(id);
        self.state
            .device_profiles
            .entry(id.to_string())
            .or_insert_with(|| DeviceProfile::clean_for_protocol(proto))
    }

    fn profile_for(&self, id: &str) -> DeviceProfile {
        if !id.is_empty() {
            if let Some(p) = self.state.device_profiles.get(id) {
                return p.clone();
            }
            return DeviceProfile::clean_for_protocol(self.protocol_of(id));
        }
        DeviceProfile::default()
    }

    fn active_profile(&self) -> DeviceProfile {
        self.profile_for(&self.active_device_id)
    }

    fn session_mut(&mut self, id: &str) -> &mut DeviceSession {
        self.sessions
            .entry(id.to_string())
            .or_insert_with(DeviceSession::clean)
    }

    fn active_gamma_table(&self) -> GammaTable {
        GammaTable::new(self.active_profile().gamma)
    }

    fn total_physical_leds(&self, id: &str) -> u16 {
        let cfg = self.profile_for(id).hardware_config;
        cfg.leds_per_segment
            .saturating_mul(cfg.segment_count as u16)
            .clamp(1, 300)
    }

    fn device_schedules(&self, id: &str) -> Vec<ScheduleRule> {
        self.state
            .schedules
            .iter()
            .filter(|r| r.target_device_or_group_id == id)
            .cloned()
            .collect()
    }

    fn push_schedules_to_chip(&mut self, id: &str, clock: LocalClock) {
        if id.is_empty() {
            return;
        }
        let rules = self.device_schedules(id);
        let sleep_off = self
            .sessions
            .get(id)
            .and_then(|s| s.sleep_timer.as_ref())
            .and_then(|t| t.hardware_off_clock);
        if let Ok(true) = self.ble.sync_hardware_schedules(id, clock, &rules, sleep_off) {
            self.session_mut(id).rtc_synced = true;
        }
    }

    fn sync_paint_to_active_device(&mut self) {
        if self.active_device_id.is_empty() {
            return;
        }
        let id = self.active_device_id.clone();
        let order = self.profile_for(&id).hardware_config.color_order;
        let total = self.total_physical_leds(&id);
        let (pixels, bright, motion, spd) = {
            let s = self.session_mut(&id);
            let px: Vec<Rgb> = s.paint.pixels().iter().copied().map(|c| order.remap(c)).collect();
            (px, s.brightness, s.paint_motion, s.paint_speed)
        };
        let _ = self.ble.send_pixels(&id, &pixels, bright, total, motion, spd);
    }

    fn sync_brightness_to_active_device(&mut self) {
        if self.active_device_id.is_empty() {
            return;
        }
        let id = self.active_device_id.clone();
        let proto = self.protocol_of(&id);
        let order = self.profile_for(&id).hardware_config.color_order;
        let gamma = self.active_gamma_table();
        let (mode_opt, bright, scene_key, scene_spd, scene_dir, palette) = {
            let s = self.session_mut(&id);
            (
                s.mode.clone(),
                s.brightness,
                s.active_scene_key.clone(),
                s.scene_speed_pct,
                s.scene_direction,
                s.custom_palette.clone(),
            )
        };
        match mode_opt {
            Some(PlaybackMode::Solid(rgb)) => {
                let corrected = gamma.apply(order.remap(rgb));
                let _ = self.ble.set_color(&id, corrected, bright);
            }
            Some(PlaybackMode::Cct { kelvin }) => {
                let _ = self.ble.set_cct(&id, kelvin, bright);
            }
            Some(PlaybackMode::Painted(_)) => {
                self.sync_paint_to_active_device();
            }
            Some(PlaybackMode::BuiltIn { .. }) if !scene_key.is_empty() => {
                if proto == ProtocolKind::ZenggeLednetWf {
                    let wire_palette: Vec<Rgb> = palette.into_iter().map(|c| order.remap(c)).collect();
                    let dir_opt = if scene_dir == 0 { None } else { Some(scene_dir) };
                    let _ = self.ble.play_firmware_scene(
                        &id,
                        &scene_key,
                        scene_spd,
                        bright,
                        dir_opt,
                        &wire_palette,
                        true,
                    );
                } else {
                    let _ = self.ble.set_brightness(&id, bright);
                }
            }
            _ => {
                let _ = self.ble.set_brightness(&id, bright);
            }
        }
    }
}

#[derive(uniffi::Object)]
pub struct FlarisController {
    inner: Mutex<EngineInner>,
}

#[uniffi::export]
impl FlarisController {
    #[uniffi::constructor]
    pub fn new(storage_dir: String) -> Arc<Self> {
        let store = LocalStore::new(storage_dir);
        let state = store.load().unwrap_or_default();
        let transport = Arc::new(RealBleOutboxTransport::new());
        let ble = DeviceManager::new(transport.clone());

        let inner = EngineInner {
            store,
            state,
            ble,
            transport,
            active_device_id: String::new(),
            sessions: HashMap::new(),
            last_software_schedule_minute: None,
        };

        Arc::new(Self {
            inner: Mutex::new(inner),
        })
    }

    // --- Real BLE Devices ---

    pub fn ingest_ble_scan_result(
        &self,
        id: String,
        name: String,
        rssi: i16,
        service_uuids: Vec<String>,
        manufacturer_ids: Vec<u16>,
    ) -> FfiDevice {
        let mut g = self.inner.lock().unwrap();
        let mut info = g.ble.ingest_discovered(DiscoveredPeripheral {
            id: id.clone(),
            name,
            rssi,
            service_uuids,
            manufacturer_ids,
            is_mock: false,
        });
        // Restore persisted per-device custom name if any
        if let Some(custom_name) = g
            .state
            .device_profiles
            .get(&id)
            .and_then(|p| p.custom_name.clone())
        {
            if !custom_name.is_empty() {
                let _ = g.ble.rename_device(&id, custom_name.clone());
                info.name = custom_name;
            }
        }
        if g.active_device_id.is_empty() && info.protocol != ProtocolKind::Unknown {
            g.active_device_id = id;
        }
        to_ffi_device(&info)
    }

    /// Called when BLE GATT services are ready on a newly connected strip.
    /// Resets that strip's runtime session to clean defaults, syncs its RTC clock,
    /// and programs any saved enabled hardware schedules directly into the strip's chip!
    pub fn notify_gatt_ready(
        &self,
        device_id: String,
        service_uuids: Vec<String>,
        clock: FfiClock,
    ) {
        let mut g = self.inner.lock().unwrap();
        let local_clock: LocalClock = clock.into();
        let has_enabled_schedules = g
            .state
            .schedules
            .iter()
            .any(|r| r.target_device_or_group_id == device_id && r.enabled);
        let _ = g.ble.on_gatt_ready(
            &device_id,
            &service_uuids,
            if has_enabled_schedules { None } else { Some(local_clock) },
        );

        // Ensure clean per-device persisted profile exists for this strip's exact protocol
        let proto = g.protocol_of(&device_id);
        g.state
            .device_profiles
            .entry(device_id.clone())
            .or_insert_with(|| DeviceProfile::clean_for_protocol(proto));

        // Reset runtime session to completely clean/zeroed state on every new connection!
        let mut fresh = DeviceSession::clean();
        if let Some(dev) = g.ble.get_device(&device_id) {
            fresh.rtc_synced = dev.capabilities.supports_hardware_schedule;
        }
        g.sessions.insert(device_id.clone(), fresh);

        // If this strip has enabled schedules, program them straight into the chip (prepends RTC sync)
        if has_enabled_schedules {
            g.push_schedules_to_chip(&device_id, local_clock);
        }

        if g.active_device_id.is_empty() {
            g.active_device_id = device_id;
        }
    }

    pub fn notify_device_disconnected(&self, device_id: String) {
        let mut g = self.inner.lock().unwrap();
        g.ble
            .set_connection_state(&device_id, ConnectionState::Disconnected);
        // Clean session on disconnect so next reconnect starts fresh
        g.sessions.remove(&device_id);
    }

    /// Processes an incoming BLE notification from a connected strip (e.g. Zengge `EA 81` or ELK `7E..01`)
    /// to synchronize real physical ON/OFF power state, color, and brightness.
    pub fn ingest_ble_notification(&self, device_id: String, payload: Vec<u8>) -> bool {
        let mut g = self.inner.lock().unwrap();
        let Some(update) = g.ble.on_notification(&device_id, &payload) else {
            return false;
        };
        if let Some(s) = g.sessions.get_mut(&device_id) {
            if let Some(b) = update.brightness {
                s.brightness = b;
            }
            if let Some(c) = update.color {
                s.selected_color = c;
            }
        }
        true
    }

    pub fn list_devices(&self) -> Vec<FfiDevice> {
        let g = self.inner.lock().unwrap();
        g.ble.list_devices().iter().map(to_ffi_device).collect()
    }

    pub fn active_device_id(&self) -> String {
        self.inner.lock().unwrap().active_device_id.clone()
    }

    pub fn get_active_session(&self) -> FfiDeviceSession {
        let g = self.inner.lock().unwrap();
        let id = g.active_device_id.clone();
        match g.sessions.get(&id) {
            Some(s) => s.to_ffi(&id),
            None => DeviceSession::clean().to_ffi(&id),
        }
    }

    pub fn select_device(&self, device_id: String) {
        let mut g = self.inner.lock().unwrap();
        g.active_device_id = device_id.clone();
        g.sessions.entry(device_id).or_insert_with(DeviceSession::clean);
    }

    pub fn connect_device(&self, device_id: String) {
        let mut g = self.inner.lock().unwrap();
        // Clean session for fresh connection
        g.sessions.insert(device_id.clone(), DeviceSession::clean());
        let _ = g.ble.connect(&device_id);
        g.active_device_id = device_id;
    }

    pub fn disconnect_device(&self, device_id: String) {
        let mut g = self.inner.lock().unwrap();
        let _ = g.ble.disconnect(&device_id);
        g.sessions.remove(&device_id);
    }

    pub fn rename_device(&self, device_id: String, new_name: String) {
        let mut g = self.inner.lock().unwrap();
        let _ = g.ble.rename_device(&device_id, new_name.clone());
        g.ensure_profile_mut(&device_id).custom_name = Some(new_name);
        g.persist();
    }

    /// Resets the selected strip's individual settings & runtime state back to clean defaults.
    pub fn reset_device_profile(&self, device_id: String) {
        let mut g = self.inner.lock().unwrap();
        if device_id.is_empty() {
            return;
        }
        let proto = g.protocol_of(&device_id);
        g.state
            .device_profiles
            .insert(device_id.clone(), DeviceProfile::clean_for_protocol(proto));
        g.state.device_configs.remove(&device_id);
        g.sessions.insert(device_id, DeviceSession::clean());
        g.persist();
    }

    pub fn set_device_power(&self, device_id: String, on: bool) {
        let mut g = self.inner.lock().unwrap();
        let _ = g.ble.set_power(&device_id, on);
    }

    pub fn sync_device_clock(&self, clock: FfiClock) -> bool {
        let mut g = self.inner.lock().unwrap();
        let id = g.active_device_id.clone();
        if id.is_empty() {
            return false;
        }
        let local_clock: LocalClock = clock.into();
        let ok = g.ble.sync_time(&id, local_clock).unwrap_or(false);
        if ok {
            g.session_mut(&id).rtc_synced = true;
            g.push_schedules_to_chip(&id, local_clock);
        }
        ok
    }

    pub fn drain_pending_ble_writes(&self) -> Vec<FfiGattWrite> {
        let mut g = self.inner.lock().unwrap();
        let _ = g.ble.flush_throttled();
        g.transport.drain_outbox()
    }

    /// Triggers a native controller-side hardware mode directly by opcode.
    pub fn play_hardware_effect(&self, effect_id: u8, speed: u8, brightness: u8) {
        let mut g = self.inner.lock().unwrap();
        let id = g.active_device_id.clone();
        if !id.is_empty() {
            let _ = g.ble.set_hardware_effect(&id, effect_id, speed, brightness);
        }
    }

    // --- Groups ---

    pub fn list_groups(&self) -> Vec<FfiGroup> {
        let g = self.inner.lock().unwrap();
        g.state
            .groups
            .iter()
            .map(|gr| FfiGroup {
                id: gr.id.clone(),
                name: gr.name.clone(),
                room_icon: gr.room_icon.clone(),
                device_ids: gr.device_ids.clone(),
            })
            .collect()
    }

    pub fn create_group(&self, name: String, device_ids: Vec<String>) -> FfiGroup {
        let mut g = self.inner.lock().unwrap();
        let id = format!("group:{}", g.state.groups.len() + 1);
        for dev_id in &device_ids {
            let _ = g.ble.set_device_group(dev_id, Some(id.clone()));
        }
        let group = DeviceGroup {
            id: id.clone(),
            name,
            room_icon: "home".into(),
            device_ids,
        };
        g.state.groups.push(group.clone());
        g.persist();
        FfiGroup {
            id: group.id,
            name: group.name,
            room_icon: group.room_icon,
            device_ids: group.device_ids,
        }
    }

    pub fn set_group_power(&self, group_id: String, on: bool) {
        let mut g = self.inner.lock().unwrap();
        let ids: Vec<String> = g
            .state
            .groups
            .iter()
            .find(|gr| gr.id == group_id)
            .map(|gr| gr.device_ids.clone())
            .unwrap_or_default();
        for id in ids {
            let _ = g.ble.set_power(&id, on);
        }
    }

    // --- Color, CCT, Brightness (strictly scoped to active device) ---

    pub fn set_solid_color(&self, argb: u32, brightness: u8, save_recent: bool) {
        let mut g = self.inner.lock().unwrap();
        let id = g.active_device_id.clone();
        if id.is_empty() {
            return;
        }
        let rgb = argb_to_rgb(argb);
        {
            let s = g.session_mut(&id);
            s.selected_color = rgb;
            s.brightness = brightness;
            s.active_scene_key.clear();
            s.mode = Some(PlaybackMode::Solid(rgb));
        }
        let order = g.profile_for(&id).hardware_config.color_order;
        let corrected = g.active_gamma_table().apply(order.remap(rgb));
        let _ = g.ble.set_color(&id, corrected, brightness);

        if save_recent {
            let prof = g.ensure_profile_mut(&id);
            prof.recent_colors.retain(|c| *c != rgb);
            prof.recent_colors.insert(0, rgb);
            prof.recent_colors.truncate(8);
            g.persist();
        }
    }

    pub fn commit_recent_color(&self, argb: u32) {
        let mut g = self.inner.lock().unwrap();
        let id = g.active_device_id.clone();
        if id.is_empty() {
            return;
        }
        let rgb = argb_to_rgb(argb);
        let prof = g.ensure_profile_mut(&id);
        prof.recent_colors.retain(|c| *c != rgb);
        prof.recent_colors.insert(0, rgb);
        prof.recent_colors.truncate(8);
        g.persist();
    }

    pub fn clear_recent_colors(&self) {
        let mut g = self.inner.lock().unwrap();
        let id = g.active_device_id.clone();
        if id.is_empty() {
            return;
        }
        g.ensure_profile_mut(&id).recent_colors.clear();
        g.persist();
    }

    pub fn set_cct(&self, kelvin: u16, brightness: u8) {
        let mut g = self.inner.lock().unwrap();
        let id = g.active_device_id.clone();
        if id.is_empty() {
            return;
        }
        {
            let s = g.session_mut(&id);
            s.cct_kelvin = kelvin;
            s.brightness = brightness;
            s.active_scene_key.clear();
            s.mode = Some(PlaybackMode::Cct { kelvin });
        }
        let _ = g.ble.set_cct(&id, kelvin, brightness);
    }

    pub fn set_brightness(&self, brightness: u8) {
        let mut g = self.inner.lock().unwrap();
        let id = g.active_device_id.clone();
        if id.is_empty() {
            return;
        }
        g.session_mut(&id).brightness = brightness;
        g.sync_brightness_to_active_device();
    }

    // --- Pixel / Segment Paint (per-device canvas) ---

    pub fn paint_pixels(&self) -> Vec<u32> {
        let g = self.inner.lock().unwrap();
        let id = &g.active_device_id;
        match g.sessions.get(id) {
            Some(s) => s.paint.pixels().iter().copied().map(rgb_to_argb).collect(),
            None => vec![0xFF00_0000; 30],
        }
    }

    pub fn paint_stroke(
        &self,
        index: u32,
        argb: u32,
        is_eraser: bool,
        mirror: bool,
        brush_radius: u32,
    ) -> Vec<u32> {
        let mut g = self.inner.lock().unwrap();
        let id = g.active_device_id.clone();
        if id.is_empty() {
            return vec![0xFF00_0000; 30];
        }
        let pixels = {
            let s = g.session_mut(&id);
            s.paint.mirror = mirror;
            s.paint.brush_radius = brush_radius.clamp(1, 5) as usize;
            let tool = if is_eraser {
                PaintTool::Eraser
            } else {
                PaintTool::Brush
            };
            s.paint.apply_stroke(index as usize, argb_to_rgb(argb), tool);
            let px = s.paint.pixels().to_vec();
            s.active_scene_key.clear();
            s.mode = Some(PlaybackMode::Painted(px.clone()));
            px
        };
        g.sync_paint_to_active_device();
        pixels.into_iter().map(rgb_to_argb).collect()
    }

    pub fn set_paint_motion(&self, motion: u8, speed_pct: u8) {
        let mut g = self.inner.lock().unwrap();
        let id = g.active_device_id.clone();
        if id.is_empty() {
            return;
        }
        {
            let s = g.session_mut(&id);
            s.paint_motion = motion;
            s.paint_speed = speed_pct.clamp(1, 100);
        }
        g.sync_paint_to_active_device();
    }

    pub fn paint_fill_gradient(&self, start_argb: u32, end_argb: u32) -> Vec<u32> {
        let mut g = self.inner.lock().unwrap();
        let id = g.active_device_id.clone();
        if id.is_empty() {
            return vec![0xFF00_0000; 30];
        }
        let pixels = {
            let s = g.session_mut(&id);
            s.paint
                .fill_gradient(argb_to_rgb(start_argb), argb_to_rgb(end_argb));
            let px = s.paint.pixels().to_vec();
            s.active_scene_key.clear();
            s.mode = Some(PlaybackMode::Painted(px.clone()));
            px
        };
        g.sync_paint_to_active_device();
        pixels.into_iter().map(rgb_to_argb).collect()
    }

    pub fn paint_undo(&self) -> Vec<u32> {
        let mut g = self.inner.lock().unwrap();
        let id = g.active_device_id.clone();
        if id.is_empty() {
            return vec![0xFF00_0000; 30];
        }
        let pixels = {
            let s = g.session_mut(&id);
            s.paint.undo();
            let px = s.paint.pixels().to_vec();
            s.mode = Some(PlaybackMode::Painted(px.clone()));
            px
        };
        g.sync_paint_to_active_device();
        pixels.into_iter().map(rgb_to_argb).collect()
    }

    pub fn paint_clear(&self) -> Vec<u32> {
        let mut g = self.inner.lock().unwrap();
        let id = g.active_device_id.clone();
        if id.is_empty() {
            return vec![0xFF00_0000; 30];
        }
        let pixels = {
            let s = g.session_mut(&id);
            s.paint.clear();
            let px = s.paint.pixels().to_vec();
            s.mode = Some(PlaybackMode::Painted(px.clone()));
            px
        };
        g.sync_paint_to_active_device();
        pixels.into_iter().map(rgb_to_argb).collect()
    }

    // --- Protocol-Native Firmware Scenes (strictly per active strip's firmware!) ---

    pub fn list_firmware_scenes(&self) -> Vec<FfiFirmwareScene> {
        let g = self.inner.lock().unwrap();
        if g.active_device_id.is_empty() {
            return Vec::new();
        }
        g.ble
            .firmware_scenes(&g.active_device_id)
            .into_iter()
            .map(|s| FfiFirmwareScene {
                id: s.id,
                key: s.key,
                name: s.name_ru,
                name_en: s.name_en,
                category: s.category,
                default_speed: s.default_speed,
                preview_style: s.preview_style,
                preview_argb: s.preview_palette.into_iter().map(rgb_to_argb).collect(),
            })
            .collect()
    }

    pub fn play_firmware_scene(
        &self,
        scene_key: String,
        speed_pct: u8,
        brightness: u8,
        direction: u8,
        custom_palette_argb: Vec<u32>,
    ) {
        let mut g = self.inner.lock().unwrap();
        let id = g.active_device_id.clone();
        if id.is_empty() || scene_key.is_empty() {
            return;
        }

        let order = g.profile_for(&id).hardware_config.color_order;
        let custom_palette: Vec<Rgb> = custom_palette_argb.iter().copied().map(argb_to_rgb).collect();
        let wire_palette: Vec<Rgb> = custom_palette.iter().copied().map(|c| order.remap(c)).collect();
        let dir_opt = if direction == 0 { None } else { Some(direction) };

        let played_meta = match g.ble.play_firmware_scene(
            &id,
            &scene_key,
            speed_pct.clamp(1, 100),
            brightness,
            dir_opt,
            &wire_palette,
            false,
        ) {
            Ok(Some(m)) => m,
            _ => return,
        };

        let preview_palette = if custom_palette.is_empty() {
            played_meta.preview_palette.clone()
        } else {
            custom_palette.clone()
        };

        let s = g.session_mut(&id);
        s.active_scene_key = scene_key;
        s.brightness = brightness;
        s.scene_speed_pct = speed_pct.clamp(1, 100);
        s.scene_direction = direction;
        s.custom_palette = custom_palette;
        s.mode = Some(PlaybackMode::BuiltIn {
            kind: preview_kind_for_style(&played_meta.preview_style),
            speed: (speed_pct as f32 / 50.0).clamp(0.2, 3.0),
            direction: match direction {
                2 => EffectDirection::Reverse,
                3 => EffectDirection::CenterOut,
                4 => EffectDirection::PingPong,
                _ => EffectDirection::Forward,
            },
            custom_palette: preview_palette,
        });
    }

    /// Adjusts animation speed smoothly WITHOUT restarting the running effect on ELK/MELK/SP110E chips,
    /// and coalesces rapid slider drags so the BLE queue never stalls or drops commands.
    pub fn set_scene_speed(&self, speed_pct: u8) {
        let mut g = self.inner.lock().unwrap();
        let id = g.active_device_id.clone();
        if id.is_empty() {
            return;
        }
        let spd = speed_pct.clamp(1, 100);
        let (scene_key, bright, dir, custom_palette) = {
            let s = g.session_mut(&id);
            s.scene_speed_pct = spd;
            if let Some(PlaybackMode::BuiltIn { speed, .. }) = &mut s.mode {
                *speed = (spd as f32 / 50.0).clamp(0.2, 3.0);
            }
            (
                s.active_scene_key.clone(),
                s.brightness,
                s.scene_direction,
                s.custom_palette.clone(),
            )
        };
        if let Ok(true) = g.ble.set_effect_speed(&id, spd) {
            return;
        }
        if !scene_key.is_empty() {
            let order = g.profile_for(&id).hardware_config.color_order;
            let wire_palette: Vec<Rgb> = custom_palette.iter().copied().map(|c| order.remap(c)).collect();
            let dir_opt = if dir == 0 { None } else { Some(dir) };
            let _ = g.ble.play_firmware_scene(
                &id,
                &scene_key,
                spd,
                bright,
                dir_opt,
                &wire_palette,
                true,
            );
        }
    }

    // --- Per-Device Custom Scenes (only for strips with custom palette support) ---

    pub fn list_effects(&self) -> Vec<FfiEffect> {
        built_in_catalog()
            .into_iter()
            .map(|e| FfiEffect {
                id: e.id,
                name: e.name,
                description: e.description,
                mood: mood_str(e.mood),
                preview_argb: e.preview_colors.into_iter().map(rgb_to_argb).collect(),
                default_speed: e.default_speed,
            })
            .collect()
    }

    pub fn play_effect(
        &self,
        effect_id: String,
        speed: f32,
        brightness: u8,
        direction: String,
        custom_palette_argb: Vec<u32>,
    ) {
        let mut g = self.inner.lock().unwrap();
        let id = g.active_device_id.clone();
        if id.is_empty() {
            return;
        }
        let custom_palette: Vec<Rgb> = custom_palette_argb.into_iter().map(argb_to_rgb).collect();
        let s = g.session_mut(&id);
        s.brightness = brightness;
        s.mode = Some(PlaybackMode::BuiltIn {
            kind: parse_effect_kind(&effect_id),
            speed: speed.clamp(0.1, 4.0),
            direction: parse_direction(&direction),
            custom_palette,
        });
    }

    pub fn list_custom_scenes(&self) -> Vec<FfiCustomScene> {
        let g = self.inner.lock().unwrap();
        let id = &g.active_device_id;
        if id.is_empty() {
            return Vec::new();
        }
        let profile = g.profile_for(id);
        profile
            .custom_scenes
            .iter()
            .map(|s| FfiCustomScene {
                id: s.id.clone(),
                name: s.name.clone(),
                mood: mood_str(s.mood),
                speed: s.speed,
                brightness: s.brightness,
                direction: direction_str(s.direction),
                colors_argb: s
                    .keyframes
                    .iter()
                    .flat_map(|kf| kf.colors.iter().copied())
                    .map(rgb_to_argb)
                    .collect(),
            })
            .collect()
    }

    pub fn save_custom_scene(
        &self,
        name: String,
        mood: String,
        speed: f32,
        brightness: u8,
        direction: String,
        colors_argb: Vec<u32>,
    ) -> FfiCustomScene {
        let mut g = self.inner.lock().unwrap();
        let dev_id = g.active_device_id.clone();
        let id = next_unique_id("scene:custom");
        let rgbs: Vec<Rgb> = if colors_argb.is_empty() {
            vec![Rgb::from_hex(0xFF4D79), Rgb::from_hex(0x38E8FF)]
        } else {
            colors_argb.iter().copied().map(argb_to_rgb).collect()
        };
        let half = (rgbs.len() / 2).max(1);
        let keyframes = vec![
            SceneKeyframe {
                position: 0.0,
                colors: rgbs[..half].to_vec(),
                brightness: 1.0,
            },
            SceneKeyframe {
                position: 0.5,
                colors: rgbs[half.min(rgbs.len() - 1)..].to_vec(),
                brightness: 0.9,
            },
        ];
        let scene = CustomScene {
            id: id.clone(),
            name: name.clone(),
            mood: parse_mood(&mood),
            speed: speed.clamp(0.1, 4.0),
            brightness,
            direction: parse_direction(&direction),
            keyframes,
        };
        if !dev_id.is_empty() {
            g.ensure_profile_mut(&dev_id).custom_scenes.push(scene);
            g.persist();
        }
        FfiCustomScene {
            id,
            name,
            mood,
            speed,
            brightness,
            direction,
            colors_argb,
        }
    }

    pub fn duplicate_custom_scene(&self, scene_id: String) -> Option<FfiCustomScene> {
        let mut g = self.inner.lock().unwrap();
        let dev_id = g.active_device_id.clone();
        if dev_id.is_empty() {
            return None;
        }
        let prof = g.ensure_profile_mut(&dev_id);
        let orig = prof.custom_scenes.iter().find(|s| s.id == scene_id)?.clone();
        let mut copy = orig;
        copy.id = next_unique_id("scene:copy");
        copy.name = format!("{} (копия)", copy.name);
        let out = FfiCustomScene {
            id: copy.id.clone(),
            name: copy.name.clone(),
            mood: mood_str(copy.mood),
            speed: copy.speed,
            brightness: copy.brightness,
            direction: direction_str(copy.direction),
            colors_argb: copy
                .keyframes
                .iter()
                .flat_map(|kf| kf.colors.iter().copied())
                .map(rgb_to_argb)
                .collect(),
        };
        prof.custom_scenes.push(copy);
        g.persist();
        Some(out)
    }

    pub fn delete_custom_scene(&self, scene_id: String) {
        let mut g = self.inner.lock().unwrap();
        let dev_id = g.active_device_id.clone();
        if dev_id.is_empty() {
            return;
        }
        g.ensure_profile_mut(&dev_id)
            .custom_scenes
            .retain(|s| s.id != scene_id);
        g.persist();
    }

    pub fn play_custom_scene(&self, scene_id: String) {
        let mut g = self.inner.lock().unwrap();
        let dev_id = g.active_device_id.clone();
        if dev_id.is_empty() {
            return;
        }
        let scene = match g
            .profile_for(&dev_id)
            .custom_scenes
            .into_iter()
            .find(|s| s.id == scene_id)
        {
            Some(s) => s,
            None => return,
        };
        let order = g.profile_for(&dev_id).hardware_config.color_order;
        let palette: Vec<Rgb> = scene
            .keyframes
            .iter()
            .flat_map(|kf| kf.colors.iter().copied())
            .map(|c| order.remap(c))
            .collect();
        let spd = (scene.speed * 50.0).round().clamp(1.0, 100.0) as u8;
        let dir = match scene.direction {
            EffectDirection::Reverse => Some(2),
            EffectDirection::CenterOut => Some(3),
            EffectDirection::PingPong => Some(4),
            EffectDirection::Forward => Some(1),
        };
        {
            let s = g.session_mut(&dev_id);
            s.active_scene_key = scene.id.clone();
            s.brightness = scene.brightness;
            s.mode = Some(PlaybackMode::CustomScene(scene.clone()));
        }
        let _ = g
            .ble
            .play_zengge_custom_palette(&dev_id, spd, scene.brightness, dir, &palette);
    }

    pub fn render_live_frame(&self, pixel_count: u32, time_secs: f32) -> Vec<u32> {
        let g = self.inner.lock().unwrap();
        let count = pixel_count.clamp(1, 120) as usize;
        let is_on = g
            .ble
            .get_device(&g.active_device_id)
            .map(|d| d.power_on)
            .unwrap_or(false);
        if !is_on {
            return vec![0xFF0A_0C14; count];
        }
        let Some(s) = g.sessions.get(&g.active_device_id) else {
            return vec![0xFF2A_2E3B; count];
        };
        let mode = match &s.mode {
            Some(m) => m.clone(),
            None => PlaybackMode::Solid(s.selected_color),
        };
        let buf = render_playback_mode(&mode, count, time_secs, s.brightness, None);
        buf.pixels.into_iter().map(rgb_to_argb).collect()
    }

    pub fn dominant_strip_color(&self, time_secs: f32) -> u32 {
        let g = self.inner.lock().unwrap();
        let Some(s) = g.sessions.get(&g.active_device_id) else {
            return 0xFFFF_FFFF;
        };
        let mode = match &s.mode {
            Some(m) => m.clone(),
            None => PlaybackMode::Solid(s.selected_color),
        };
        let buf = render_playback_mode(&mode, 16, time_secs, 255, None);
        rgb_to_argb(buf.average_color())
    }

    // --- Per-Device Hardware & Software Schedules + Sleep Timer ---

    /// Lists schedule rules strictly for the currently active strip!
    pub fn list_schedules(&self) -> Vec<FfiScheduleRule> {
        let g = self.inner.lock().unwrap();
        let active_id = &g.active_device_id;
        g.state
            .schedules
            .iter()
            .filter(|r| active_id.is_empty() || r.target_device_or_group_id == *active_id)
            .map(|r| {
                let (kind, color, dur) = match &r.action {
                    ScheduleAction::PowerOn => ("power_on".into(), 0xFFFFB84Du32, 0),
                    ScheduleAction::PowerOff => ("power_off".into(), 0xFF38E8FFu32, 0),
                    ScheduleAction::SetColor { color, .. } => {
                        ("color".into(), rgb_to_argb(*color), 0)
                    }
                    ScheduleAction::RunEffect { .. } => ("effect".into(), 0xFF9D6BFFu32, 0),
                    ScheduleAction::RunScene { .. } => ("scene".into(), 0xFFFF4D79u32, 0),
                    ScheduleAction::SunriseFade {
                        target_color,
                        duration_minutes,
                    } => (
                        "sunrise".into(),
                        rgb_to_argb(*target_color),
                        *duration_minutes,
                    ),
                    ScheduleAction::SunsetFade { duration_minutes } => {
                        ("sunset".into(), 0xFFFF512Fu32, *duration_minutes)
                    }
                };
                FfiScheduleRule {
                    id: r.id.clone(),
                    name: r.name.clone(),
                    enabled: r.enabled,
                    target_id: r.target_device_or_group_id.clone(),
                    hour: r.hour,
                    minute: r.minute,
                    weekdays_mask: r.weekdays.0,
                    action_kind: kind,
                    color_argb: color,
                    duration_minutes: dur,
                }
            })
            .collect()
    }

    pub fn add_schedule(
        &self,
        name: String,
        hour: u8,
        minute: u8,
        weekdays_mask: u8,
        action_kind: String,
        color_argb: u32,
        duration_minutes: u16,
        clock: FfiClock,
    ) -> FfiScheduleRule {
        let mut g = self.inner.lock().unwrap();
        let id = next_unique_id("sched");
        let target_id = g.active_device_id.clone();
        let local_clock: LocalClock = clock.into();

        let action = match action_kind.as_str() {
            "power_on" => ScheduleAction::PowerOn,
            "power_off" => ScheduleAction::PowerOff,
            "sunrise" => ScheduleAction::SunriseFade {
                target_color: argb_to_rgb(color_argb),
                duration_minutes: duration_minutes.max(5),
            },
            "sunset" => ScheduleAction::SunsetFade {
                duration_minutes: duration_minutes.max(5),
            },
            _ => ScheduleAction::SetColor {
                color: argb_to_rgb(color_argb),
                brightness: 230,
            },
        };

        // On 2-slot chips (ELK/MELK: 1 ON + 1 OFF), disable any older enabled rule of the same slot
        // so the newly added rule is unambiguously the one programmed into hardware!
        if let Some(dev) = g.ble.get_device(&target_id) {
            if dev.capabilities.hardware_schedule_slots == 2 {
                let is_off = matches!(action, ScheduleAction::PowerOff | ScheduleAction::SunsetFade { .. });
                for existing in g.state.schedules.iter_mut() {
                    if existing.target_device_or_group_id == target_id && existing.enabled {
                        let ex_off = matches!(existing.action, ScheduleAction::PowerOff | ScheduleAction::SunsetFade { .. });
                        if ex_off == is_off {
                            existing.enabled = false;
                        }
                    }
                }
            }
        }

        let rule = ScheduleRule {
            id: id.clone(),
            name: name.clone(),
            enabled: true,
            target_device_or_group_id: target_id.clone(),
            hour: hour.min(23),
            minute: minute.min(59),
            weekdays: WeekdayMask(weekdays_mask),
            action,
        };
        g.state.schedules.push(rule);
        g.persist();
        g.push_schedules_to_chip(&target_id, local_clock);

        FfiScheduleRule {
            id,
            name,
            enabled: true,
            target_id,
            hour: hour.min(23),
            minute: minute.min(59),
            weekdays_mask,
            action_kind,
            color_argb,
            duration_minutes,
        }
    }

    pub fn toggle_schedule(&self, schedule_id: String, enabled: bool, clock: FfiClock) {
        let mut g = self.inner.lock().unwrap();
        let local_clock: LocalClock = clock.into();
        let target_info = g
            .state
            .schedules
            .iter()
            .find(|r| r.id == schedule_id)
            .map(|r| {
                let is_off = matches!(r.action, ScheduleAction::PowerOff | ScheduleAction::SunsetFade { .. });
                (r.target_device_or_group_id.clone(), is_off)
            });

        let Some((target_id, is_off)) = target_info else {
            return;
        };

        if enabled {
            if let Some(dev) = g.ble.get_device(&target_id) {
                if dev.capabilities.hardware_schedule_slots == 2 {
                    for existing in g.state.schedules.iter_mut() {
                        if existing.target_device_or_group_id == target_id && existing.id != schedule_id && existing.enabled {
                            let ex_off = matches!(existing.action, ScheduleAction::PowerOff | ScheduleAction::SunsetFade { .. });
                            if ex_off == is_off {
                                existing.enabled = false;
                            }
                        }
                    }
                }
            }
        }

        if let Some(r) = g.state.schedules.iter_mut().find(|r| r.id == schedule_id) {
            r.enabled = enabled;
        }
        g.persist();
        g.push_schedules_to_chip(&target_id, local_clock);
    }

    pub fn delete_schedule(&self, schedule_id: String, clock: FfiClock) {
        let mut g = self.inner.lock().unwrap();
        let local_clock: LocalClock = clock.into();
        let target_id = g
            .state
            .schedules
            .iter()
            .find(|r| r.id == schedule_id)
            .map(|r| r.target_device_or_group_id.clone())
            .unwrap_or_else(|| g.active_device_id.clone());
        g.state.schedules.retain(|r| r.id != schedule_id);
        g.persist();
        g.push_schedules_to_chip(&target_id, local_clock);
    }

    /// Starts a sleep timer on the active strip.
    /// If the strip supports hardware timers (ELK-BLEDDM, ELK-BLEDOM, MELK, Zengge),
    /// immediately syncs RTC and programs a one-shot OFF timer into the chip so it turns off even if Bluetooth disconnects!
    pub fn start_sleep_timer(&self, minutes: u32, fade_out_seconds: u32, clock: FfiClock) {
        let mut g = self.inner.lock().unwrap();
        let target = g.active_device_id.clone();
        if target.is_empty() || minutes == 0 {
            return;
        }
        let local_clock: LocalClock = clock.into();
        let supports_hw = g
            .ble
            .get_device(&target)
            .map(|d| d.capabilities.supports_hardware_schedule)
            .unwrap_or(false);
        // Hardware timers fire at HH:MM:00 — compute the exact target clock & exact remaining seconds
        // so the countdown matches the chip's switch-off to the exact second (never triggers early!).
        let (target_clock, remaining_secs) = if supports_hw {
            local_clock.hardware_sleep_target(minutes)
        } else {
            let t = local_clock.plus_minutes(minutes);
            (t, minutes * 60)
        };
        {
            let s = g.session_mut(&target);
            s.sleep_base_brightness = s.brightness;
            s.sleep_timer = Some(SleepTimer {
                target_device_or_group_id: target.clone(),
                remaining_seconds: remaining_secs,
                fade_out_seconds: fade_out_seconds.min(remaining_secs / 2),
                hardware_off_clock: Some(target_clock),
            });
        }
        if supports_hw {
            g.push_schedules_to_chip(&target, local_clock);
        }
    }

    pub fn cancel_sleep_timer(&self, clock: FfiClock) {
        let mut g = self.inner.lock().unwrap();
        let target = g.active_device_id.clone();
        if target.is_empty() {
            return;
        }
        let local_clock: LocalClock = clock.into();
        if let Some(s) = g.sessions.get_mut(&target) {
            s.sleep_timer = None;
        }
        g.push_schedules_to_chip(&target, local_clock);
    }

    /// Ticks active sleep timers using exact wall-clock diff (zero coroutine drift!)
    /// AND evaluates software schedules for strips without hardware timers.
    pub fn tick_timers(&self, delta_seconds: u32, clock: FfiClock) -> u32 {
        let mut g = self.inner.lock().unwrap();
        let local_clock: LocalClock = clock.into();

        // 1. Tick sleep timers across all devices using real wall-clock remaining seconds
        let dev_ids: Vec<String> = g.sessions.keys().cloned().collect();
        for dev_id in dev_ids {
            let supports_hw = g
                .ble
                .get_device(&dev_id)
                .map(|d| d.capabilities.supports_hardware_schedule)
                .unwrap_or(false);
            let tick_res = g.sessions.get_mut(&dev_id).and_then(|s| {
                s.sleep_timer.as_mut().map(|t| {
                    let (scale, done) = if let Some(target_clk) = t.hardware_off_clock {
                        let rem = local_clock.seconds_until(target_clk);
                        t.remaining_seconds = rem;
                        if rem == 0 {
                            (0.0, true)
                        } else if !supports_hw && t.fade_out_seconds > 0 && rem <= t.fade_out_seconds {
                            ((rem as f32 / t.fade_out_seconds as f32).clamp(0.0, 1.0), false)
                        } else {
                            (1.0, false)
                        }
                    } else {
                        tick_sleep_timer(t, delta_seconds)
                    };
                    (scale, done, s.sleep_base_brightness, supports_hw)
                })
            });
            if let Some((scale, done, base_b, has_hw_timer)) = tick_res {
                if done {
                    if let Some(s) = g.sessions.get_mut(&dev_id) {
                        s.sleep_timer = None;
                        s.brightness = base_b;
                    }
                    let _ = g.ble.set_power(&dev_id, false);
                    if has_hw_timer {
                        // Disarm the one-shot hardware timer slot / restore recurring rules
                        g.push_schedules_to_chip(&dev_id, local_clock);
                    }
                } else if scale < 1.0 && !has_hw_timer {
                    let scaled_b = (base_b as f32 * scale).round().clamp(1.0, 255.0) as u8;
                    if let Some(s) = g.sessions.get_mut(&dev_id) {
                        s.brightness = scaled_b;
                    }
                    let _ = g.ble.set_brightness(&dev_id, scaled_b);
                }
            }
        }

        // 2. Evaluate software schedule rules once per local minute for connected devices WITHOUT hardware timers
        let minute_key = (
            local_clock.year,
            local_clock.month,
            local_clock.day,
            local_clock.hour,
            local_clock.minute,
        );
        if g.last_software_schedule_minute != Some(minute_key) {
            g.last_software_schedule_minute = Some(minute_key);
            let matched: Vec<(String, ScheduleAction)> = matching_rules(
                &g.state.schedules,
                local_clock.weekday_zero_mon(),
                local_clock.hour,
                local_clock.minute,
            )
            .into_iter()
            .map(|r| (r.target_device_or_group_id.clone(), r.action.clone()))
            .collect();

            for (dev_id, action) in matched {
                let is_connected_no_hw = g
                    .ble
                    .get_device(&dev_id)
                    .map(|d| d.state == ConnectionState::Connected && !d.capabilities.supports_hardware_schedule)
                    .unwrap_or(false);
                if !is_connected_no_hw {
                    continue;
                }
                match action {
                    ScheduleAction::PowerOn => {
                        let _ = g.ble.set_power(&dev_id, true);
                    }
                    ScheduleAction::PowerOff | ScheduleAction::SunsetFade { .. } => {
                        let _ = g.ble.set_power(&dev_id, false);
                    }
                    ScheduleAction::SetColor { color, brightness } => {
                        let order = g.profile_for(&dev_id).hardware_config.color_order;
                        let _ = g.ble.set_color(&dev_id, order.remap(color), brightness);
                    }
                    ScheduleAction::SunriseFade { target_color, .. } => {
                        let order = g.profile_for(&dev_id).hardware_config.color_order;
                        let _ = g.ble.set_color(&dev_id, order.remap(target_color), 255);
                    }
                    _ => {}
                }
            }
        }

        g.sessions
            .get(&g.active_device_id)
            .and_then(|s| s.sleep_timer.as_ref())
            .map(|t| t.remaining_seconds)
            .unwrap_or(0)
    }

    /// Applies IC type, RGB wiring order, LEDs per segment, and segment count individually to the active strip.
    pub fn apply_strip_hardware_config(
        &self,
        ic_type: u8,
        color_order: String,
        leds_per_segment: u16,
        segment_count: u8,
    ) {
        let mut g = self.inner.lock().unwrap();
        let order = ColorOrder::from_str_lossy(&color_order);
        let cfg = StripHardwareConfig {
            ic_type,
            color_order: order,
            leds_per_segment: leds_per_segment.clamp(1, 1024),
            segment_count: segment_count.clamp(1, 32),
        };
        let id = g.active_device_id.clone();
        if !id.is_empty() {
            g.ensure_profile_mut(&id).hardware_config = cfg.clone();
            let supports_ic = g
                .ble
                .get_device(&id)
                .map(|d| d.capabilities.supports_ic_config)
                .unwrap_or(false);
            if supports_ic {
                let _ = g.ble.set_ic_config(
                    &id,
                    cfg.leds_per_segment,
                    cfg.segment_count,
                    cfg.ic_type,
                    order.code(),
                );
            }
        } else {
            g.state.settings.hardware_config = cfg;
        }
        g.persist();
    }

    // --- Settings (global UI + per-device gamma/hardware/recent colors) ---

    pub fn get_settings(&self) -> FfiSettings {
        let g = self.inner.lock().unwrap();
        let s = &g.state.settings;
        let prof = g.active_profile();
        let hw = &prof.hardware_config;
        FfiSettings {
            theme_mode: match s.theme_mode {
                ThemeMode::System => "system".into(),
                ThemeMode::Light => "light".into(),
                ThemeMode::Dark => "dark".into(),
                ThemeMode::Amoled => "amoled".into(),
            },
            accent_palette: match s.accent_palette {
                AccentPalette::SystemDynamic => "system_dynamic".into(),
                AccentPalette::Monochrome => "monochrome".into(),
                AccentPalette::FlarisCoral => "flaris_coral".into(),
                AccentPalette::AuroraCyan => "aurora_cyan".into(),
                AccentPalette::ElectricViolet => "electric_violet".into(),
                AccentPalette::SolarAmber => "solar_amber".into(),
                AccentPalette::EmeraldMint => "emerald_mint".into(),
                AccentPalette::CrimsonRose => "crimson_rose".into(),
                AccentPalette::OceanCobalt => "ocean_cobalt".into(),
                AccentPalette::NordicSlate => "nordic_slate".into(),
            },
            sync_accent_with_strip: s.sync_accent_with_strip,
            frosted_glass_enabled: s.frosted_glass_enabled,
            gamma: prof.gamma,
            recent_colors_argb: prof.recent_colors.iter().copied().map(rgb_to_argb).collect(),
            ic_type: hw.ic_type,
            color_order: hw.color_order.as_str().into(),
            leds_per_segment: hw.leds_per_segment,
            segment_count: hw.segment_count,
            language: s.language.clone(),
        }
    }

    pub fn update_settings(&self, settings: FfiSettings) {
        let mut g = self.inner.lock().unwrap();
        let gamma_clamped = settings.gamma.clamp(1.0, 3.2);
        let id = g.active_device_id.clone();

        g.state.settings = AppSettings {
            theme_mode: match settings.theme_mode.as_str() {
                "light" => ThemeMode::Light,
                "dark" => ThemeMode::Dark,
                "amoled" => ThemeMode::Amoled,
                _ => ThemeMode::System,
            },
            accent_palette: match settings.accent_palette.as_str() {
                "monochrome" => AccentPalette::Monochrome,
                "flaris_coral" => AccentPalette::FlarisCoral,
                "aurora_cyan" => AccentPalette::AuroraCyan,
                "electric_violet" => AccentPalette::ElectricViolet,
                "solar_amber" => AccentPalette::SolarAmber,
                "emerald_mint" => AccentPalette::EmeraldMint,
                "crimson_rose" => AccentPalette::CrimsonRose,
                "ocean_cobalt" => AccentPalette::OceanCobalt,
                "nordic_slate" => AccentPalette::NordicSlate,
                _ => AccentPalette::SystemDynamic,
            },
            sync_accent_with_strip: settings.sync_accent_with_strip,
            frosted_glass_enabled: settings.frosted_glass_enabled,
            gamma: gamma_clamped,
            recent_colors: Vec::new(),
            hardware_config: g.state.settings.hardware_config.clone(),
            language: match settings.language.as_str() {
                "ru" => "ru".into(),
                "en" => "en".into(),
                _ => "system".into(),
            },
        };

        // Save gamma individually per active strip!
        if !id.is_empty() {
            g.ensure_profile_mut(&id).gamma = gamma_clamped;
        }
        g.persist();
    }
}

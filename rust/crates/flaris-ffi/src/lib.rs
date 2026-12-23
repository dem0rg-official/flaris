use std::sync::{Arc, Mutex};
use std::time::{SystemTime, UNIX_EPOCH};

use flaris_ble::{BleError, BleTransport, DeviceManager, DiscoveredPeripheral, GattWrite};
use flaris_core::{
    AccentPalette, AppSettings, BuiltInEffectKind, ColorOrder, ConnectionState, CustomScene,
    DeviceGroup, DeviceInfo, EffectDirection, EffectMood, GammaTable, PlaybackMode, ProtocolKind,
    Rgb, SceneKeyframe, ScheduleAction, ScheduleRule, SleepTimer, StripHardwareConfig, ThemeMode,
    WeekdayMask,
};
use flaris_engine::{built_in_catalog, render_playback_mode, PaintCanvas, PaintTool};
use flaris_protocols::{find_zengge_scene, scene_palette_rgbs, ZENGGE_FIRMWARE_SCENES};
use flaris_scheduler::tick_sleep_timer;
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
        // Real BLE scanning is performed by Android BluetoothLeScanner and fed via ingest_ble_scan_result.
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
        });
        Ok(())
    }
}

#[derive(Debug, Clone, uniffi::Record)]
pub struct FfiGattWrite {
    pub device_id: String,
    pub service_uuid: String,
    pub characteristic_uuid: String,
    pub payload: Vec<u8>,
}

#[derive(Debug, Clone, uniffi::Record)]
pub struct FfiDevice {
    pub id: String,
    pub name: String,
    pub advertised_name: String,
    pub protocol: String,
    pub supports_cct: bool,
    pub supports_addressable: bool,
    pub supports_hardware_schedule: bool,
    pub state: String,
    pub rssi: i16,
    pub power_on: bool,
    pub brightness: u8,
    pub color_argb: u32,
    pub pixel_count: u16,
    pub group_id: Option<String>,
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
    pub category: String,
    pub default_speed: u8,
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

fn protocol_str(p: ProtocolKind) -> String {
    match p {
        ProtocolKind::ElkBledom => "ELK-BLEDOM".into(),
        ProtocolKind::ZenggeLednetWf => "LEDnetWF".into(),
        ProtocolKind::Unknown => "BLE".into(),
    }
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

fn parse_effect_kind(id: &str) -> BuiltInEffectKind {
    built_in_catalog()
        .into_iter()
        .find(|e| e.id == id)
        .map(|e| e.kind)
        .unwrap_or(BuiltInEffectKind::KnightRiderScanner)
}

fn to_ffi_device(d: &DeviceInfo) -> FfiDevice {
    FfiDevice {
        id: d.id.clone(),
        name: d.name.clone(),
        advertised_name: d.advertised_name.clone(),
        protocol: protocol_str(d.protocol),
        supports_cct: d.capabilities.supports_cct,
        supports_addressable: d.capabilities.supports_addressable,
        supports_hardware_schedule: d.capabilities.supports_hardware_schedule,
        state: state_str(d.state),
        rssi: d.rssi,
        power_on: d.power_on,
        brightness: d.brightness,
        color_argb: rgb_to_argb(d.current_color),
        pixel_count: d.pixel_count,
        group_id: d.group_id.clone(),
    }
}

struct EngineInner {
    store: LocalStore,
    state: PersistedState,
    ble: DeviceManager,
    transport: Arc<RealBleOutboxTransport>,
    active_device_id: String,
    active_mode: PlaybackMode,
    active_brightness: u8,
    gamma: GammaTable,
    paint: PaintCanvas,
    paint_motion: u8,
    paint_speed: u8,
    sleep_timer: Option<SleepTimer>,
    sleep_base_brightness: u8,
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

    fn active_hardware_config(&self) -> StripHardwareConfig {
        if !self.active_device_id.is_empty() {
            if let Some(cfg) = self.state.device_configs.get(&self.active_device_id) {
                return cfg.clone();
            }
        }
        self.state.settings.hardware_config.clone()
    }

    fn total_physical_leds(&self) -> u16 {
        let cfg = self.active_hardware_config();
        cfg.leds_per_segment
            .saturating_mul(cfg.segment_count as u16)
            .clamp(1, 300)
    }

    fn sync_paint_to_active_device(&mut self) {
        if self.active_device_id.is_empty() {
            return;
        }
        let order = self.active_hardware_config().color_order;
        let pixels: Vec<Rgb> = self
            .paint
            .pixels()
            .iter()
            .copied()
            .map(|c| order.remap(c))
            .collect();
        let total = self.total_physical_leds();
        let id = self.active_device_id.clone();
        let bright = self.active_brightness;
        let motion = self.paint_motion;
        let spd = self.paint_speed;
        let _ = self
            .ble
            .send_pixels(&id, &pixels, bright, total, motion, spd);
    }

    fn sync_current_frame_to_active_device(&mut self, _time_secs: f32) {
        if self.active_device_id.is_empty() {
            return;
        }
        let id = self.active_device_id.clone();
        let bright = self.active_brightness;
        let order = self.active_hardware_config().color_order;
        match &self.active_mode {
            PlaybackMode::Solid(rgb) => {
                let remapped = order.remap(*rgb);
                let corrected = self.gamma.apply(remapped);
                let _ = self.ble.set_color(&id, corrected, bright);
            }
            PlaybackMode::Cct { kelvin } => {
                let _ = self.ble.set_cct(&id, *kelvin, bright);
            }
            PlaybackMode::Painted(_) => {
                self.sync_paint_to_active_device();
            }
            _ => {}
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
        let gamma = GammaTable::new(state.settings.gamma);
        let transport = Arc::new(RealBleOutboxTransport::new());
        let ble = DeviceManager::new(transport.clone());

        let inner = EngineInner {
            store,
            state,
            ble,
            transport,
            active_device_id: String::new(),
            active_mode: PlaybackMode::Solid(Rgb::from_hex(0xFF4D79)),
            active_brightness: 230,
            gamma,
            paint: PaintCanvas::new(30),
            paint_motion: 0,
            paint_speed: 80,
            sleep_timer: None,
            sleep_base_brightness: 230,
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
        let info = g.ble.ingest_discovered(DiscoveredPeripheral {
            id: id.clone(),
            name,
            rssi,
            service_uuids,
            manufacturer_ids,
            is_mock: false,
        });
        if g.active_device_id.is_empty() && info.protocol != ProtocolKind::Unknown {
            g.active_device_id = id;
        }
        to_ffi_device(&info)
    }

    pub fn notify_gatt_ready(&self, device_id: String, service_uuids: Vec<String>) {
        let mut g = self.inner.lock().unwrap();
        let _ = g.ble.on_gatt_ready(&device_id, &service_uuids);
        if g.active_device_id.is_empty() {
            g.active_device_id = device_id;
        }
    }

    pub fn notify_device_disconnected(&self, device_id: String) {
        let mut g = self.inner.lock().unwrap();
        g.ble
            .set_connection_state(&device_id, ConnectionState::Disconnected);
    }

    pub fn list_devices(&self) -> Vec<FfiDevice> {
        let g = self.inner.lock().unwrap();
        g.ble.list_devices().iter().map(to_ffi_device).collect()
    }

    pub fn active_device_id(&self) -> String {
        self.inner.lock().unwrap().active_device_id.clone()
    }

    pub fn select_device(&self, device_id: String) {
        let mut g = self.inner.lock().unwrap();
        g.active_device_id = device_id;
    }

    pub fn connect_device(&self, device_id: String) {
        let mut g = self.inner.lock().unwrap();
        let _ = g.ble.connect(&device_id);
        g.active_device_id = device_id;
    }

    pub fn disconnect_device(&self, device_id: String) {
        let mut g = self.inner.lock().unwrap();
        let _ = g.ble.disconnect(&device_id);
    }

    pub fn rename_device(&self, device_id: String, new_name: String) {
        let mut g = self.inner.lock().unwrap();
        let _ = g.ble.rename_device(&device_id, new_name);
    }

    pub fn set_device_power(&self, device_id: String, on: bool) {
        let mut g = self.inner.lock().unwrap();
        let _ = g.ble.set_power(&device_id, on);
    }

    pub fn drain_pending_ble_writes(&self) -> Vec<FfiGattWrite> {
        let mut g = self.inner.lock().unwrap();
        let _ = g.ble.flush_throttled();
        g.transport.drain_outbox()
    }

    /// Streams the current animation frame to the active connected BLE strip (throttled in Rust).
    pub fn stream_frame_to_active_ble(&self, time_secs: f32) {
        let mut g = self.inner.lock().unwrap();
        let is_animated = matches!(
            g.active_mode,
            PlaybackMode::BuiltIn { .. } | PlaybackMode::CustomScene(_)
        );
        if is_animated {
            g.sync_current_frame_to_active_device(time_secs);
        }
    }

    /// Triggers a native controller-side hardware mode (ELK-BLEDOM 0x80..0x9c or LEDnetWF symphony).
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

    // --- Color, CCT, Brightness ---

    /// Sets solid RGB color live. Pass `save_recent = false` while dragging to avoid spamming recent colors.
    pub fn set_solid_color(&self, argb: u32, brightness: u8, save_recent: bool) {
        let mut g = self.inner.lock().unwrap();
        let rgb = argb_to_rgb(argb);
        g.active_brightness = brightness;
        g.active_mode = PlaybackMode::Solid(rgb);
        let id = g.active_device_id.clone();
        let remapped = g.active_hardware_config().color_order.remap(rgb);
        let corrected = g.gamma.apply(remapped);
        if !id.is_empty() {
            let _ = g.ble.set_color(&id, corrected, brightness);
        }

        if save_recent {
            g.state.settings.recent_colors.retain(|c| *c != rgb);
            g.state.settings.recent_colors.insert(0, rgb);
            g.state.settings.recent_colors.truncate(8);
            g.persist();
        }
    }

    pub fn commit_recent_color(&self, argb: u32) {
        let mut g = self.inner.lock().unwrap();
        let rgb = argb_to_rgb(argb);
        g.state.settings.recent_colors.retain(|c| *c != rgb);
        g.state.settings.recent_colors.insert(0, rgb);
        g.state.settings.recent_colors.truncate(8);
        g.persist();
    }

    pub fn clear_recent_colors(&self) {
        let mut g = self.inner.lock().unwrap();
        g.state.settings.recent_colors.clear();
        g.persist();
    }

    pub fn set_cct(&self, kelvin: u16, brightness: u8) {
        let mut g = self.inner.lock().unwrap();
        g.active_brightness = brightness;
        g.active_mode = PlaybackMode::Cct { kelvin };
        let id = g.active_device_id.clone();
        if !id.is_empty() {
            let _ = g.ble.set_cct(&id, kelvin, brightness);
        }
    }

    pub fn set_brightness(&self, brightness: u8) {
        let mut g = self.inner.lock().unwrap();
        g.active_brightness = brightness;
        g.sync_current_frame_to_active_device(0.0);
    }

    // --- Pixel / Segment Paint ---

    pub fn paint_pixels(&self) -> Vec<u32> {
        let g = self.inner.lock().unwrap();
        g.paint.pixels().iter().copied().map(rgb_to_argb).collect()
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
        g.paint.mirror = mirror;
        g.paint.brush_radius = brush_radius.clamp(1, 5) as usize;
        let tool = if is_eraser {
            PaintTool::Eraser
        } else {
            PaintTool::Brush
        };
        g.paint.apply_stroke(index as usize, argb_to_rgb(argb), tool);
        let pixels = g.paint.pixels().to_vec();
        g.active_mode = PlaybackMode::Painted(pixels.clone());
        g.sync_paint_to_active_device();
        pixels.into_iter().map(rgb_to_argb).collect()
    }

    pub fn set_paint_motion(&self, motion: u8, speed_pct: u8) {
        let mut g = self.inner.lock().unwrap();
        g.paint_motion = motion;
        g.paint_speed = speed_pct.clamp(1, 100);
        g.sync_paint_to_active_device();
    }

    pub fn paint_fill_gradient(&self, start_argb: u32, end_argb: u32) -> Vec<u32> {
        let mut g = self.inner.lock().unwrap();
        g.paint
            .fill_gradient(argb_to_rgb(start_argb), argb_to_rgb(end_argb));
        let pixels = g.paint.pixels().to_vec();
        g.active_mode = PlaybackMode::Painted(pixels.clone());
        g.sync_paint_to_active_device();
        pixels.into_iter().map(rgb_to_argb).collect()
    }

    pub fn paint_undo(&self) -> Vec<u32> {
        let mut g = self.inner.lock().unwrap();
        g.paint.undo();
        let pixels = g.paint.pixels().to_vec();
        g.active_mode = PlaybackMode::Painted(pixels.clone());
        g.sync_paint_to_active_device();
        pixels.into_iter().map(rgb_to_argb).collect()
    }

    pub fn paint_clear(&self) -> Vec<u32> {
        let mut g = self.inner.lock().unwrap();
        g.paint.clear();
        let pixels = g.paint.pixels().to_vec();
        g.active_mode = PlaybackMode::Painted(pixels.clone());
        g.sync_paint_to_active_device();
        pixels.into_iter().map(rgb_to_argb).collect()
    }

    // --- Native Zengge Firmware Scenes (0xE1 0x01 — runs on strip MCU even when BT is off!) ---

    pub fn list_firmware_scenes(&self) -> Vec<FfiFirmwareScene> {
        ZENGGE_FIRMWARE_SCENES
            .iter()
            .map(|s| FfiFirmwareScene {
                id: s.id,
                key: s.key.to_string(),
                name: s.name.to_string(),
                category: s.category.to_string(),
                default_speed: s.default_speed,
                preview_argb: s
                    .default_palette
                    .iter()
                    .copied()
                    .map(|h| 0xFF00_0000 | h)
                    .collect(),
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
        let Some(scene) = find_zengge_scene(&scene_key) else {
            return;
        };
        g.active_brightness = brightness;
        let order = g.active_hardware_config().color_order;
        let raw_palette: Vec<Rgb> = if custom_palette_argb.is_empty() {
            scene_palette_rgbs(scene)
        } else {
            custom_palette_argb.iter().copied().map(argb_to_rgb).collect()
        };
        let wire_palette: Vec<Rgb> = raw_palette.iter().copied().map(|c| order.remap(c)).collect();

        // Update local UI visualizer preview with the scene's colors & speed
        g.active_mode = PlaybackMode::BuiltIn {
            kind: BuiltInEffectKind::GradientWave,
            speed: (speed_pct as f32 / 50.0).clamp(0.2, 3.0),
            direction: match direction {
                2 => EffectDirection::Reverse,
                3 => EffectDirection::CenterOut,
                4 => EffectDirection::PingPong,
                _ => EffectDirection::Forward,
            },
            custom_palette: raw_palette,
        };

        let id = g.active_device_id.clone();
        if !id.is_empty() {
            let dir_opt = if direction == 0 { None } else { Some(direction) };
            let _ = g.ble.play_zengge_firmware_scene(
                &id,
                scene,
                speed_pct,
                brightness,
                dir_opt,
                &wire_palette,
            );
        }
    }

    // --- Built-in Effects & Custom Scenes ---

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
        g.active_brightness = brightness;
        let custom_palette: Vec<Rgb> = custom_palette_argb.into_iter().map(argb_to_rgb).collect();
        g.active_mode = PlaybackMode::BuiltIn {
            kind: parse_effect_kind(&effect_id),
            speed: speed.clamp(0.1, 4.0),
            direction: parse_direction(&direction),
            custom_palette,
        };
        g.sync_current_frame_to_active_device(0.0);
    }

    pub fn list_custom_scenes(&self) -> Vec<FfiCustomScene> {
        let g = self.inner.lock().unwrap();
        g.state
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
        g.state.custom_scenes.push(scene);
        g.persist();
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
        let orig = g
            .state
            .custom_scenes
            .iter()
            .find(|s| s.id == scene_id)?
            .clone();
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
        g.state.custom_scenes.push(copy);
        g.persist();
        Some(out)
    }

    pub fn delete_custom_scene(&self, scene_id: String) {
        let mut g = self.inner.lock().unwrap();
        g.state.custom_scenes.retain(|s| s.id != scene_id);
        g.persist();
    }

    pub fn play_custom_scene(&self, scene_id: String) {
        let mut g = self.inner.lock().unwrap();
        if let Some(scene) = g
            .state
            .custom_scenes
            .iter()
            .find(|s| s.id == scene_id)
            .cloned()
        {
            g.active_brightness = scene.brightness;
            let order = g.active_hardware_config().color_order;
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
            g.active_mode = PlaybackMode::CustomScene(scene.clone());
            let id = g.active_device_id.clone();
            if !id.is_empty() {
                // Run user's custom scene natively on the controller MCU via 0xE1 0x01!
                let base_template = &ZENGGE_FIRMWARE_SCENES[1]; // Smooth multi-color flow
                let _ = g.ble.play_zengge_firmware_scene(
                    &id,
                    base_template,
                    spd,
                    scene.brightness,
                    dir,
                    &palette,
                );
            }
        }
    }

    pub fn render_live_frame(&self, pixel_count: u32, time_secs: f32) -> Vec<u32> {
        let g = self.inner.lock().unwrap();
        let is_on = g
            .ble
            .get_device(&g.active_device_id)
            .map(|d| d.power_on)
            .unwrap_or(true);
        let count = pixel_count.clamp(1, 120) as usize;
        if !is_on {
            return vec![0xFF0A_0C14; count];
        }
        let buf = render_playback_mode(&g.active_mode, count, time_secs, g.active_brightness, None);
        buf.pixels.into_iter().map(rgb_to_argb).collect()
    }

    pub fn dominant_strip_color(&self, time_secs: f32) -> u32 {
        let g = self.inner.lock().unwrap();
        let buf = render_playback_mode(&g.active_mode, 16, time_secs, 255, None);
        rgb_to_argb(buf.average_color())
    }

    // --- Schedules & Sleep Timer ---

    pub fn list_schedules(&self) -> Vec<FfiScheduleRule> {
        let g = self.inner.lock().unwrap();
        g.state
            .schedules
            .iter()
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
    ) -> FfiScheduleRule {
        let mut g = self.inner.lock().unwrap();
        let id = next_unique_id("sched");
        let target_id = g.active_device_id.clone();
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

    pub fn toggle_schedule(&self, schedule_id: String, enabled: bool) {
        let mut g = self.inner.lock().unwrap();
        if let Some(r) = g.state.schedules.iter_mut().find(|r| r.id == schedule_id) {
            r.enabled = enabled;
            g.persist();
        }
    }

    pub fn delete_schedule(&self, schedule_id: String) {
        let mut g = self.inner.lock().unwrap();
        g.state.schedules.retain(|r| r.id != schedule_id);
        g.persist();
    }

    pub fn start_sleep_timer(&self, minutes: u32, fade_out_seconds: u32) {
        let mut g = self.inner.lock().unwrap();
        let target = g.active_device_id.clone();
        g.sleep_base_brightness = g.active_brightness;
        g.sleep_timer = Some(SleepTimer {
            target_device_or_group_id: target,
            remaining_seconds: minutes * 60,
            fade_out_seconds,
        });
    }

    pub fn cancel_sleep_timer(&self) {
        self.inner.lock().unwrap().sleep_timer = None;
    }

    pub fn tick_sleep(&self, delta_seconds: u32) -> u32 {
        let mut g = self.inner.lock().unwrap();
        let (scale, done, target, remaining) = match g.sleep_timer.as_mut() {
            Some(t) => {
                let (s, d) = tick_sleep_timer(t, delta_seconds);
                (s, d, t.target_device_or_group_id.clone(), t.remaining_seconds)
            }
            None => return 0,
        };
        if done {
            g.sleep_timer = None;
            g.active_brightness = g.sleep_base_brightness;
            if !target.is_empty() {
                let _ = g.ble.set_power(&target, false);
            }
        } else if scale < 1.0 {
            let scaled_b = (g.sleep_base_brightness as f32 * scale).round().clamp(1.0, 255.0) as u8;
            g.active_brightness = scaled_b;
            g.sync_current_frame_to_active_device(0.0);
        }
        remaining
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
        let order = match color_order.as_str() {
            "rbg" => ColorOrder::Rbg,
            "grb" => ColorOrder::Grb,
            "gbr" => ColorOrder::Gbr,
            "brg" => ColorOrder::Brg,
            "bgr" => ColorOrder::Bgr,
            _ => ColorOrder::Rgb,
        };
        let cfg = StripHardwareConfig {
            ic_type,
            color_order: order,
            leds_per_segment: leds_per_segment.clamp(1, 1024),
            segment_count: segment_count.clamp(1, 32),
        };
        let id = g.active_device_id.clone();
        if !id.is_empty() {
            g.state.device_configs.insert(id.clone(), cfg.clone());
            let _ = g.ble.set_ic_config(
                &id,
                cfg.leds_per_segment,
                cfg.segment_count,
                cfg.ic_type,
                order.code(),
            );
        } else {
            g.state.settings.hardware_config = cfg;
        }
        g.persist();
    }

    // --- Settings ---

    pub fn get_settings(&self) -> FfiSettings {
        let g = self.inner.lock().unwrap();
        let s = &g.state.settings;
        let hw = g.active_hardware_config();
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
            gamma: s.gamma,
            recent_colors_argb: s.recent_colors.iter().copied().map(rgb_to_argb).collect(),
            ic_type: hw.ic_type,
            color_order: match hw.color_order {
                ColorOrder::Rgb => "rgb".into(),
                ColorOrder::Rbg => "rbg".into(),
                ColorOrder::Grb => "grb".into(),
                ColorOrder::Gbr => "gbr".into(),
                ColorOrder::Brg => "brg".into(),
                ColorOrder::Bgr => "bgr".into(),
            },
            leds_per_segment: hw.leds_per_segment,
            segment_count: hw.segment_count,
            language: s.language.clone(),
        }
    }

    pub fn update_settings(&self, settings: FfiSettings) {
        let mut g = self.inner.lock().unwrap();
        let order = match settings.color_order.as_str() {
            "rbg" => ColorOrder::Rbg,
            "grb" => ColorOrder::Grb,
            "gbr" => ColorOrder::Gbr,
            "brg" => ColorOrder::Brg,
            "bgr" => ColorOrder::Bgr,
            _ => ColorOrder::Rgb,
        };
        let hw = StripHardwareConfig {
            ic_type: settings.ic_type,
            color_order: order,
            leds_per_segment: settings.leds_per_segment.clamp(1, 1024),
            segment_count: settings.segment_count.clamp(1, 32),
        };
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
            gamma: settings.gamma.clamp(1.0, 3.2),
            recent_colors: settings
                .recent_colors_argb
                .into_iter()
                .map(argb_to_rgb)
                .collect(),
            hardware_config: hw,
            language: match settings.language.as_str() {
                "ru" => "ru".into(),
                "en" => "en".into(),
                _ => "system".into(),
            },
        };
        g.gamma = GammaTable::new(g.state.settings.gamma);
        g.persist();
    }
}

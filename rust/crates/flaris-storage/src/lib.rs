use std::collections::HashMap;
use std::fs;
use std::path::{Path, PathBuf};

use flaris_core::{
    AppSettings, CustomScene, DeviceGroup, EffectDirection, EffectMood, Rgb, SceneKeyframe,
    ScheduleRule, StripHardwareConfig,
};
use serde::{Deserialize, Serialize};
use thiserror::Error;

#[derive(Debug, Error)]
pub enum StorageError {
    #[error("io error: {0}")]
    Io(#[from] std::io::Error),
    #[error("json error: {0}")]
    Json(#[from] serde_json::Error),
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct PersistedState {
    pub settings: AppSettings,
    pub groups: Vec<DeviceGroup>,
    pub custom_scenes: Vec<CustomScene>,
    pub schedules: Vec<ScheduleRule>,
    /// Per-device hardware strip configuration keyed by BLE device ID (MAC address).
    #[serde(default)]
    pub device_configs: HashMap<String, StripHardwareConfig>,
}

impl Default for PersistedState {
    fn default() -> Self {
        Self {
            settings: AppSettings::default(),
            groups: Vec::new(),
            custom_scenes: vec![
                CustomScene {
                    id: "scene:flaris_dusk".into(),
                    name: "Вечерний Flaris".into(),
                    mood: EffectMood::Calm,
                    speed: 0.7,
                    brightness: 230,
                    direction: EffectDirection::Forward,
                    keyframes: vec![
                        SceneKeyframe {
                            position: 0.0,
                            colors: vec![Rgb::from_hex(0xFF4D79), Rgb::from_hex(0xFFB84D)],
                            brightness: 1.0,
                        },
                        SceneKeyframe {
                            position: 0.5,
                            colors: vec![Rgb::from_hex(0x9D6BFF), Rgb::from_hex(0x38E8FF)],
                            brightness: 0.85,
                        },
                    ],
                },
            ],
            schedules: Vec::new(),
            device_configs: HashMap::new(),
        }
    }
}

pub struct LocalStore {
    path: PathBuf,
}

impl LocalStore {
    pub fn new(dir: impl AsRef<Path>) -> Self {
        Self {
            path: dir.as_ref().join("flaris_state.json"),
        }
    }

    pub fn load(&self) -> Result<PersistedState, StorageError> {
        if !self.path.exists() {
            return Ok(PersistedState::default());
        }
        let raw = fs::read_to_string(&self.path)?;
        Ok(serde_json::from_str(&raw).unwrap_or_default())
    }

    pub fn save(&self, state: &PersistedState) -> Result<(), StorageError> {
        if let Some(parent) = self.path.parent() {
            fs::create_dir_all(parent)?;
        }
        let tmp = self.path.with_extension("json.tmp");
        let serialized = serde_json::to_string_pretty(state)?;
        fs::write(&tmp, serialized)?;
        fs::rename(tmp, &self.path)?;
        Ok(())
    }
}

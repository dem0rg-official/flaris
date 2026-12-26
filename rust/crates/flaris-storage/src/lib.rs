use std::collections::HashMap;
use std::fs;
use std::path::{Path, PathBuf};

use flaris_core::{
    AppSettings, CustomScene, DeviceGroup, DeviceProfile, ScheduleRule, StripHardwareConfig,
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
    #[serde(default)]
    pub groups: Vec<DeviceGroup>,
    /// Legacy global custom scenes (kept only for backward-compatible loading).
    #[serde(default)]
    pub custom_scenes: Vec<CustomScene>,
    #[serde(default)]
    pub schedules: Vec<ScheduleRule>,
    /// Legacy per-device hardware strip config (migrated automatically into `device_profiles`).
    #[serde(default)]
    pub device_configs: HashMap<String, StripHardwareConfig>,
    /// Full per-device individual profile keyed by BLE device ID (MAC address).
    #[serde(default)]
    pub device_profiles: HashMap<String, DeviceProfile>,
}

impl Default for PersistedState {
    fn default() -> Self {
        Self {
            settings: AppSettings::default(),
            groups: Vec::new(),
            custom_scenes: Vec::new(),
            schedules: Vec::new(),
            device_configs: HashMap::new(),
            device_profiles: HashMap::new(),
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
        let mut state: PersistedState = serde_json::from_str(&raw).unwrap_or_default();
        // Migrate legacy `device_configs` into `device_profiles` if not yet present
        for (id, hw) in state.device_configs.clone() {
            state.device_profiles.entry(id).or_insert_with(|| DeviceProfile {
                custom_name: None,
                hardware_config: hw,
                gamma: state.settings.gamma,
                recent_colors: Vec::new(),
                custom_scenes: Vec::new(),
            });
        }
        Ok(state)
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

use std::path::PathBuf;
use serde::{Serialize, Deserialize};
use crate::mapping::Preset;
use crate::presets;

#[derive(Serialize, Deserialize, Clone, Debug)]
pub struct GlobalConfig {
    pub last_preset: String,
    pub midi_channel: u8,
    pub velocity: u8,
    pub octave_offset: i32,
    pub always_on_top: bool,
    pub pitch_bend_range: i32,
    pub pitch_bend_ramp_ms: u32,
}

impl Default for GlobalConfig {
    fn default() -> Self {
        Self {
            last_preset: "Chromatic 4-Row".into(),
            midi_channel: 0,
            velocity: 100,
            octave_offset: 0,
            always_on_top: false,
            pitch_bend_range: 2,
            pitch_bend_ramp_ms: 50,
        }
    }
}

impl GlobalConfig {
    pub fn save(&self) -> Result<(), Box<dyn std::error::Error>> {
        let path = config_path();
        let json = serde_json::to_string_pretty(self)?;
        std::fs::write(&path, json)?;
        Ok(())
    }
}

pub fn config_dir() -> PathBuf {
    // Use ~/.config/qkeys regardless of platform convention
    let home = dirs::home_dir().expect("No home directory");
    home.join(".config").join("qkeys")
}

pub fn presets_dir() -> PathBuf {
    config_dir().join("presets")
}

pub fn config_path() -> PathBuf {
    config_dir().join("config.json")
}

pub fn ensure_config_dir() {
    let presets = presets_dir();
    if !presets.exists() {
        std::fs::create_dir_all(&presets).expect("Failed to create config directory");
    }
    // Write built-in presets if they don't exist
    for preset in presets::builtin_presets() {
        let filename = preset.name.to_lowercase().replace(' ', "-") + ".json";
        let path = presets.join(&filename);
        if !path.exists() {
            let json = serde_json::to_string_pretty(&preset).expect("Failed to serialize preset");
            std::fs::write(&path, json).expect("Failed to write preset");
        }
    }
}

pub fn load_config() -> GlobalConfig {
    let path = config_path();
    if path.exists() {
        let data = std::fs::read_to_string(&path).unwrap_or_default();
        serde_json::from_str(&data).unwrap_or_default()
    } else {
        GlobalConfig::default()
    }
}

pub fn load_preset(name: &str) -> Option<Preset> {
    // First try loading from disk
    let filename = name.to_lowercase().replace(' ', "-") + ".json";
    let path = presets_dir().join(&filename);
    if path.exists() {
        let data = std::fs::read_to_string(&path).ok()?;
        serde_json::from_str(&data).ok()
    } else {
        // Fall back to built-in
        presets::builtin_presets().into_iter().find(|p| p.name == name)
    }
}

pub fn list_presets() -> Vec<String> {
    let mut names = Vec::new();
    let dir = presets_dir();
    if let Ok(entries) = std::fs::read_dir(&dir) {
        for entry in entries.flatten() {
            if entry.path().extension().is_some_and(|e| e == "json")
                && let Ok(data) = std::fs::read_to_string(entry.path())
                    && let Ok(preset) = serde_json::from_str::<Preset>(&data) {
                        names.push(preset.name);
                    }
        }
    }
    if names.is_empty() {
        names = presets::builtin_presets().iter().map(|p| p.name.clone()).collect();
    }
    names.sort();
    names
}

pub fn save_preset(preset: &Preset) -> Result<(), Box<dyn std::error::Error>> {
    let filename = preset.name.to_lowercase().replace(' ', "-") + ".json";
    let path = presets_dir().join(filename);
    let json = serde_json::to_string_pretty(preset)?;
    std::fs::write(path, json)?;
    Ok(())
}

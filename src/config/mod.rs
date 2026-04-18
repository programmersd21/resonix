//! Configuration management for Resonix.

use crate::error::Result;
use crate::input::KeyMap;
use serde::{Deserialize, Serialize};
use std::fs;
use std::path::PathBuf;

pub mod defaults;

/// Theme configuration.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ThemeConfig {
    /// Optional custom accent color (color name or hex)
    pub accent_color: Option<String>,
    /// Whether to show album art (if available)
    pub show_album_art: bool,
}

impl Default for ThemeConfig {
    fn default() -> Self {
        Self {
            accent_color: None,
            show_album_art: false,
        }
    }
}

/// Keybindings configuration.
pub type KeyMapConfig = KeyMap;

/// Main configuration struct.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Config {
    /// Directories to index for music
    pub music_dirs: Vec<PathBuf>,
    /// Default playback volume (0.0 to 1.0)
    pub volume: f32,
    /// Keybindings
    pub keybindings: KeyMapConfig,
    /// Theme settings
    pub theme: ThemeConfig,
    /// Log level (trace, debug, info, warn, error)
    pub log_level: String,
}

impl Default for Config {
    fn default() -> Self {
        Self {
            music_dirs: defaults::default_music_dirs(),
            volume: defaults::DEFAULT_VOLUME,
            keybindings: KeyMap::default(),
            theme: ThemeConfig::default(),
            log_level: "info".to_string(),
        }
    }
}

impl Config {
    /// Loads configuration from the standard location, or creates a default config if missing.
    pub fn load() -> Result<Self> {
        let config_path = Self::config_path()?;

        if config_path.exists() {
            let content = fs::read_to_string(&config_path)?;
            let config: Config = toml::from_str(&content)?;
            Ok(config)
        } else {
            // Create default config
            let config = Config::default();
            config.save()?;
            tracing::info!("Created default config at: {}", config_path.display());
            Ok(config)
        }
    }

    /// Saves the configuration to disk.
    pub fn save(&self) -> Result<()> {
        let config_path = Self::config_path()?;

        if let Some(parent) = config_path.parent() {
            fs::create_dir_all(parent)?;
        }

        let content = toml::to_string_pretty(self)?;
        fs::write(&config_path, content)?;

        Ok(())
    }

    /// Returns the configuration file path.
    pub fn config_path() -> Result<PathBuf> {
        let config_dir = dirs::config_dir().ok_or_else(|| {
            crate::error::Error::Config("Could not determine config directory".to_string())
        })?;

        Ok(config_dir.join("resonix").join("config.toml"))
    }

    /// Returns the data directory (for database and other state).
    pub fn data_dir() -> Result<PathBuf> {
        let data_dir = dirs::data_dir().ok_or_else(|| {
            crate::error::Error::Config("Could not determine data directory".to_string())
        })?;

        Ok(data_dir.join("resonix"))
    }

    /// Returns the database file path.
    pub fn database_path() -> Result<PathBuf> {
        let data_dir = Self::data_dir()?;
        fs::create_dir_all(&data_dir)?;
        Ok(data_dir.join("library.db"))
    }

    /// Returns the log file path.
    pub fn log_path() -> Result<PathBuf> {
        let data_dir = Self::data_dir()?;
        fs::create_dir_all(&data_dir)?;
        Ok(data_dir.join("resonix.log"))
    }

    /// Clamps volume to valid range [0.0, 1.0].
    pub fn clamp_volume(&mut self) {
        self.volume = self.volume.clamp(0.0, 1.0);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_config_default() {
        let config = Config::default();
        assert!(config.volume >= 0.0 && config.volume <= 1.0);
        assert!(!config.music_dirs.is_empty());
    }

    #[test]
    fn test_config_clamp_volume() {
        let mut config = Config::default();
        config.volume = 2.0;
        config.clamp_volume();
        assert_eq!(config.volume, 1.0);

        config.volume = -0.5;
        config.clamp_volume();
        assert_eq!(config.volume, 0.0);
    }
}

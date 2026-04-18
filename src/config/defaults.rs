//! Default configuration values.

use std::path::PathBuf;

/// Default playback volume.
pub const DEFAULT_VOLUME: f32 = 0.7;

/// Returns the default music directories to scan.
pub fn default_music_dirs() -> Vec<PathBuf> {
    let mut dirs = Vec::new();

    // XDG Music directory
    if let Some(music_dir) = dirs::audio_dir() {
        dirs.push(music_dir);
    }

    // Home directory as fallback
    if dirs.is_empty() {
        if let Some(home_dir) = dirs::home_dir() {
            dirs.push(home_dir.join("Music"));
        }
    }

    dirs
}

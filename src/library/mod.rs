//! Library management and music file indexing.

pub mod db;
pub mod scanner;

use crate::config::Config;
use crate::error::Result;
use crate::events::LibraryEvent;
use crate::types::Track;
use crossbeam_channel::Sender;
use std::path::PathBuf;
use std::sync::Arc;
use std::time::SystemTime;
use tokio::task;

/// Runs the library scanner in a tokio blocking task.
pub async fn run_library_scanner(
    config: Arc<Config>,
    db_path: PathBuf,
    tx: Sender<LibraryEvent>,
) -> Result<()> {
    let config = config.clone();
    let tx = tx.clone();

    task::spawn_blocking(move || {
        // Open database in this thread
        let db = match db::LibraryDb::open(&db_path) {
            Ok(db) => db,
            Err(e) => {
                tracing::error!("Failed to open database: {}", e);
                return;
            }
        };

        let _ = tx.send(LibraryEvent::ScanStarted);

        // Collect all tracks from configured directories
        let mut all_tracks: Vec<(PathBuf, Track, u64)> = Vec::new();

        for music_dir in &config.music_dirs {
            if !music_dir.exists() {
                tracing::warn!("Music directory does not exist: {}", music_dir.display());
                continue;
            }

            match scanner::scan_directory(music_dir, &tx) {
                Ok(tracks) => all_tracks.extend(tracks),
                Err(e) => {
                    tracing::error!("Failed to scan {}: {}", music_dir.display(), e);
                }
            }
        }

        // Record current time for stale track deletion
        let now_secs = SystemTime::now()
            .duration_since(SystemTime::UNIX_EPOCH)
            .unwrap()
            .as_secs() as i64;

        // Upsert tracks, deduplicating by file hash
        let mut seen_hashes = std::collections::HashSet::new();
        let mut new_track_id = 1u64;

        for (path, mut track, file_hash) in all_tracks {
            // Skip duplicates
            if !seen_hashes.insert(file_hash) {
                continue;
            }

            // Assign ID and insert
            track.id = new_track_id;
            new_track_id += 1;

            if let Err(e) = db.upsert(&track, file_hash, now_secs) {
                tracing::error!("Failed to upsert track {}: {}", path.display(), e);
            }
        }

        // Delete stale tracks (not updated in this scan)
        match db.delete_stale(now_secs) {
            Ok(count) => {
                if count > 0 {
                    tracing::info!("Deleted {} stale tracks", count);
                }
            }
            Err(e) => {
                tracing::error!("Failed to delete stale tracks: {}", e);
            }
        }

        let _ = tx.send(LibraryEvent::ScanComplete);
    })
    .await
    .ok();

    Ok(())
}

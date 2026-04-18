//! Library scanner for discovering and indexing music files.

use crate::error::Result;
use crate::events::LibraryEvent;
use crate::types::{Track, TrackId};
use lofty::prelude::Accessor;
use lofty::file::{TaggedFileExt, AudioFile};
use std::fs;
use std::path::PathBuf;
use std::time::SystemTime;
use walkdir::WalkDir;

/// Music file extensions to scan.
const SUPPORTED_EXTENSIONS: &[&str] = &["mp3", "flac", "ogg", "m4a", "aac", "wav", "opus", "ape", "wv"];

/// Computes a hash of file metadata for deduplication.
pub fn compute_file_hash(path: &PathBuf, metadata: &fs::Metadata) -> u64 {
    use std::collections::hash_map::DefaultHasher;
    use std::hash::{Hash, Hasher};

    let mut hasher = DefaultHasher::new();
    path.to_string_lossy().hash(&mut hasher);

    if let Ok(modified) = metadata.modified() {
        if let Ok(duration) = modified.duration_since(SystemTime::UNIX_EPOCH) {
            duration.as_secs().hash(&mut hasher);
        }
    }

    metadata.len().hash(&mut hasher);
    hasher.finish()
}

/// Decodes metadata from a file using lofty.
pub fn decode_metadata(path: &PathBuf) -> Result<Track> {
    let tagged_file = lofty::read_from_path(path)?;
    let tag = tagged_file.primary_tag().or_else(|| tagged_file.first_tag());

    let mut track = Track::new(
        0,
        path.clone(),
        tag.as_ref()
            .and_then(|t| t.title())
            .map(|t| t.to_string())
            .unwrap_or_else(|| {
                path.file_stem()
                    .and_then(|s| s.to_str())
                    .unwrap_or("Unknown")
                    .to_string()
            }),
        tag.as_ref()
            .and_then(|t| t.artist())
            .map(|a| a.to_string())
            .unwrap_or_else(|| "Unknown".to_string()),
        tag.as_ref()
            .and_then(|t| t.album())
            .map(|a| a.to_string())
            .unwrap_or_else(|| "Unknown".to_string()),
        std::time::Duration::from_secs(tagged_file.properties().duration().as_secs()),
    );

    if let Some(tag_ref) = tag {
        track.track_no = tag_ref.track().map(|n| n as u16);
        track.year = tag_ref.year().map(|n| n as u16);
        if let Some(genre) = tag_ref.genre() {
            track.genre = Some(genre.to_string());
        }
    }

    Ok(track)
}

/// Scans a directory for music files and yields metadata.
pub fn scan_directory(
    path: &PathBuf,
    tx: &crossbeam_channel::Sender<LibraryEvent>,
) -> Result<Vec<(PathBuf, Track, u64)>> {
    let mut results = Vec::new();
    let mut count = 0;

    for entry in WalkDir::new(path)
        .into_iter()
        .filter_map(|e| e.ok())
        .filter(|e| e.path().is_file())
    {
        let file_path = entry.path().to_path_buf();

        // Check extension
        if !file_path
            .extension()
            .and_then(|ext| ext.to_str())
            .map(|ext| SUPPORTED_EXTENSIONS.contains(&ext.to_lowercase().as_str()))
            .unwrap_or(false)
        {
            continue;
        }

        // Try to read metadata
        match fs::metadata(&file_path) {
            Ok(metadata) => {
                let file_hash = compute_file_hash(&file_path, &metadata);

                match decode_metadata(&file_path) {
                    Ok(mut track) => {
                        track.file_hash = file_hash;
                        results.push((file_path, track, file_hash));
                        count += 1;

                        if count % 50 == 0 {
                            let _ = tx.try_send(LibraryEvent::ScanProgress {
                                scanned: count,
                                total: count,
                            });
                        }
                    }
                    Err(e) => {
                        tracing::warn!("Failed to decode {}: {}", file_path.display(), e);
                    }
                }
            }
            Err(e) => {
                tracing::warn!("Failed to read metadata for {}: {}", file_path.display(), e);
            }
        }
    }

    Ok(results)
}

/// Next available track ID.
#[allow(dead_code)]
static NEXT_TRACK_ID: std::sync::atomic::AtomicU64 = std::sync::atomic::AtomicU64::new(1);

/// Allocates a unique track ID.
#[allow(dead_code)]
pub fn allocate_track_id() -> TrackId {
    NEXT_TRACK_ID.fetch_add(1, std::sync::atomic::Ordering::SeqCst)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_supported_extensions() {
        assert!(SUPPORTED_EXTENSIONS.contains(&"mp3"));
        assert!(SUPPORTED_EXTENSIONS.contains(&"flac"));
        assert!(!SUPPORTED_EXTENSIONS.contains(&"txt"));
    }

    #[test]
    fn test_file_hash_consistency() {
        // Create a temporary file for testing
        use std::io::Write;
        use tempfile::NamedTempFile;

        let mut file = NamedTempFile::new().expect("Failed to create temp file");
        file.write_all(b"test content").expect("Failed to write to temp file");
        
        let path = file.path().to_path_buf();
        let metadata = fs::metadata(&path).expect("Failed to read metadata");

        let hash1 = compute_file_hash(&path, &metadata);
        let hash2 = compute_file_hash(&path, &metadata);

        assert_eq!(hash1, hash2);
    }

    #[test]
    fn test_allocate_track_id() {
        let id1 = allocate_track_id();
        let id2 = allocate_track_id();
        assert_ne!(id1, id2);
        assert!(id2 > id1);
    }
}

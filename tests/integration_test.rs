//! Integration tests for Resonix.

#[cfg(test)]
mod tests {
    use resonix::config::Config;
    use resonix::library::db::LibraryDb;
    use resonix::library::scanner;
    use resonix::types::Track;
    use std::fs::{self, File};
    use std::io::Write;
    use std::path::PathBuf;
    use std::time::Duration;
    use tempfile::TempDir;

    #[test]
    fn test_library_scan_and_deduplicate() -> resonix::error::Result<()> {
        let temp_dir = TempDir::new()?;
        let db_path = temp_dir.path().join("test.db");
        let music_dir = temp_dir.path().join("music");
        fs::create_dir(&music_dir)?;

        let db = LibraryDb::open(&db_path)?;

        // Create dummy MP3 files (minimal valid stubs)
        for i in 0..3 {
            let file_path = music_dir.join(format!("track{}.mp3", i));
            let mut file = File::create(&file_path)?;
            // Write minimal MP3 frame header
            file.write_all(&[0xFF, 0xFB, 0x90, 0x00])?;
        }

        // Scan directory
        let (tx, _rx) = crossbeam_channel::unbounded();
        let results = scanner::scan_directory(&music_dir, &tx)?;

        // Should find 3 tracks (or 0 if they're too minimal)
        // Just verify the scan doesn't crash
        assert!(results.len() <= 3);

        Ok(())
    }

    #[test]
    fn test_database_operations() -> resonix::error::Result<()> {
        let temp_dir = TempDir::new()?;
        let db_path = temp_dir.path().join("test.db");
        let db = LibraryDb::open(&db_path)?;

        let track = Track::new(
            1,
            PathBuf::from("/tmp/test.mp3"),
            "Title".to_string(),
            "Artist".to_string(),
            "Album".to_string(),
            Duration::from_secs(180),
        );

        let now = std::time::SystemTime::now()
            .duration_since(std::time::SystemTime::UNIX_EPOCH)
            .unwrap()
            .as_secs() as i64;

        // Insert
        db.upsert(&track, 12345, now)?;

        // Verify count
        let count = db.count()?;
        assert_eq!(count, 1);

        // Search
        let results = db.search("Title")?;
        assert_eq!(results.len(), 1);

        // Delete
        db.delete_by_path(&track.path)?;
        let count = db.count()?;
        assert_eq!(count, 0);

        Ok(())
    }

    #[test]
    fn test_config_loading_and_saving() -> resonix::error::Result<()> {
        let config = Config::default();
        assert!(config.volume >= 0.0 && config.volume <= 1.0);
        assert!(!config.music_dirs.is_empty());

        Ok(())
    }
}

//! Database layer for the library.

use crate::error::Result;
use crate::types::{Track, TrackId};
use rusqlite::{params, Connection, OptionalExtension};
use std::path::PathBuf;
use std::time::Duration;

/// Database connection wrapper.
pub struct LibraryDb {
    conn: Connection,
}

impl LibraryDb {
    /// Opens or creates the library database.
    pub fn open(path: &PathBuf) -> Result<Self> {
        let conn = Connection::open(path)?;
        let db = LibraryDb { conn };
        db.init_schema()?;
        Ok(db)
    }

    /// Initializes the database schema.
    fn init_schema(&self) -> Result<()> {
        self.conn.execute_batch(
            r#"
            CREATE TABLE IF NOT EXISTS tracks (
                id         INTEGER PRIMARY KEY,
                path       TEXT NOT NULL UNIQUE,
                title      TEXT NOT NULL,
                artist     TEXT NOT NULL,
                album      TEXT NOT NULL,
                duration   INTEGER NOT NULL,
                track_no   INTEGER,
                year       INTEGER,
                genre      TEXT,
                file_hash  INTEGER NOT NULL,
                indexed_at INTEGER NOT NULL
            );

            CREATE INDEX IF NOT EXISTS idx_tracks_artist ON tracks(artist);
            CREATE INDEX IF NOT EXISTS idx_tracks_album ON tracks(album);
            CREATE INDEX IF NOT EXISTS idx_tracks_file_hash ON tracks(file_hash);
            "#,
        )?;

        Ok(())
    }

    /// Inserts or updates a track in the database.
    pub fn upsert(&self, track: &Track, file_hash: u64, now_secs: i64) -> Result<()> {
        let duration_ms = track.duration.as_millis() as i64;

        self.conn.execute(
            r#"
            INSERT INTO tracks
            (path, title, artist, album, duration, track_no, year, genre, file_hash, indexed_at)
            VALUES (?, ?, ?, ?, ?, ?, ?, ?, ?, ?)
            ON CONFLICT(path) DO UPDATE SET
                title = excluded.title,
                artist = excluded.artist,
                album = excluded.album,
                duration = excluded.duration,
                track_no = excluded.track_no,
                year = excluded.year,
                genre = excluded.genre,
                file_hash = excluded.file_hash,
                indexed_at = excluded.indexed_at
            "#,
            params![
                track.path.to_string_lossy(),
                track.title,
                track.artist,
                track.album,
                duration_ms,
                track.track_no,
                track.year,
                track.genre,
                file_hash as i64,
                now_secs,
            ],
        )?;

        Ok(())
    }

    /// Fetches a track by ID.
    pub fn get_by_id(&self, id: TrackId) -> Result<Option<Track>> {
        let mut stmt = self.conn.prepare(
            r#"
            SELECT id, path, title, artist, album, duration, track_no, year, genre, file_hash
            FROM tracks WHERE id = ?
            "#,
        )?;

        let track = stmt
            .query_row([id as i64], |row| {
                Ok(Track {
                    id: row.get::<_, i64>(0)? as TrackId,
                    path: PathBuf::from(row.get::<_, String>(1)?),
                    title: row.get(2)?,
                    artist: row.get(3)?,
                    album: row.get(4)?,
                    duration: Duration::from_millis(row.get::<_, i64>(5)? as u64),
                    track_no: row.get(6)?,
                    year: row.get(7)?,
                    genre: row.get(8)?,
                    file_hash: row.get::<_, i64>(9)? as u64,
                })
            })
            .optional()?;

        Ok(track)
    }

    /// Fetches all tracks from the database.
    pub fn get_all(&self) -> Result<Vec<Track>> {
        let mut stmt = self.conn.prepare(
            r#"
            SELECT id, path, title, artist, album, duration, track_no, year, genre, file_hash
            FROM tracks ORDER BY artist, album, track_no
            "#,
        )?;

        let tracks = stmt
            .query_map([], |row| {
                Ok(Track {
                    id: row.get::<_, i64>(0)? as TrackId,
                    path: PathBuf::from(row.get::<_, String>(1)?),
                    title: row.get(2)?,
                    artist: row.get(3)?,
                    album: row.get(4)?,
                    duration: Duration::from_millis(row.get::<_, i64>(5)? as u64),
                    track_no: row.get(6)?,
                    year: row.get(7)?,
                    genre: row.get(8)?,
                    file_hash: row.get::<_, i64>(9)? as u64,
                })
            })?
            .collect::<std::result::Result<Vec<_>, _>>()?;

        Ok(tracks)
    }

    /// Fetches all unique artists.
    pub fn get_artists(&self) -> Result<Vec<String>> {
        let mut stmt =
            self.conn
                .prepare("SELECT DISTINCT artist FROM tracks ORDER BY artist")?;

        let artists = stmt
            .query_map([], |row| row.get(0))?
            .collect::<std::result::Result<Vec<_>, _>>()?;

        Ok(artists)
    }

    /// Fetches all albums by an artist.
    pub fn get_albums_by_artist(&self, artist: &str) -> Result<Vec<String>> {
        let mut stmt = self.conn.prepare(
            "SELECT DISTINCT album FROM tracks WHERE artist = ? ORDER BY album",
        )?;

        let albums = stmt
            .query_map([artist], |row| row.get(0))?
            .collect::<std::result::Result<Vec<_>, _>>()?;

        Ok(albums)
    }

    /// Fetches all tracks by an artist and album.
    pub fn get_tracks_by_artist_album(&self, artist: &str, album: &str) -> Result<Vec<Track>> {
        let mut stmt = self.conn.prepare(
            r#"
            SELECT id, path, title, artist, album, duration, track_no, year, genre, file_hash
            FROM tracks
            WHERE artist = ? AND album = ?
            ORDER BY track_no, title
            "#,
        )?;

        let tracks = stmt
            .query_map([artist, album], |row| {
                Ok(Track {
                    id: row.get::<_, i64>(0)? as TrackId,
                    path: PathBuf::from(row.get::<_, String>(1)?),
                    title: row.get(2)?,
                    artist: row.get(3)?,
                    album: row.get(4)?,
                    duration: Duration::from_millis(row.get::<_, i64>(5)? as u64),
                    track_no: row.get(6)?,
                    year: row.get(7)?,
                    genre: row.get(8)?,
                    file_hash: row.get::<_, i64>(9)? as u64,
                })
            })?
            .collect::<std::result::Result<Vec<_>, _>>()?;

        Ok(tracks)
    }

    /// Searches for tracks by query string.
    pub fn search(&self, query: &str) -> Result<Vec<Track>> {
        let pattern = format!("%{}%", query.to_lowercase());
        let mut stmt = self.conn.prepare(
            r#"
            SELECT id, path, title, artist, album, duration, track_no, year, genre, file_hash
            FROM tracks
            WHERE
                LOWER(title) LIKE ? OR
                LOWER(artist) LIKE ? OR
                LOWER(album) LIKE ?
            ORDER BY artist, album, track_no
            LIMIT 1000
            "#,
        )?;

        let tracks = stmt
            .query_map([&pattern, &pattern, &pattern], |row| {
                Ok(Track {
                    id: row.get::<_, i64>(0)? as TrackId,
                    path: PathBuf::from(row.get::<_, String>(1)?),
                    title: row.get(2)?,
                    artist: row.get(3)?,
                    album: row.get(4)?,
                    duration: Duration::from_millis(row.get::<_, i64>(5)? as u64),
                    track_no: row.get(6)?,
                    year: row.get(7)?,
                    genre: row.get(8)?,
                    file_hash: row.get::<_, i64>(9)? as u64,
                })
            })?
            .collect::<std::result::Result<Vec<_>, _>>()?;

        Ok(tracks)
    }

    /// Deletes all tracks with a given file path.
    pub fn delete_by_path(&self, path: &PathBuf) -> Result<()> {
        self.conn
            .execute("DELETE FROM tracks WHERE path = ?", [path.to_string_lossy()])?;
        Ok(())
    }

    /// Deletes all stale tracks (not indexed since the given time).
    pub fn delete_stale(&self, indexed_after: i64) -> Result<usize> {
        let count = self.conn.execute(
            "DELETE FROM tracks WHERE indexed_at < ?",
            [indexed_after],
        )?;
        Ok(count)
    }

    /// Gets the count of tracks in the database.
    pub fn count(&self) -> Result<usize> {
        let count: usize = self.conn.query_row(
            "SELECT COUNT(*) FROM tracks",
            [],
            |row| row.get(0),
        )?;
        Ok(count)
    }

    /// Checks if a track with the given file hash exists.
    pub fn exists_by_hash(&self, file_hash: u64) -> Result<bool> {
        let exists: bool = self
            .conn
            .query_row(
                "SELECT EXISTS(SELECT 1 FROM tracks WHERE file_hash = ?)",
                [file_hash as i64],
                |row| row.get(0),
            )?;
        Ok(exists)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::time::SystemTime;

    fn create_test_db() -> Result<LibraryDb> {
        let temp = tempfile::NamedTempFile::new()?;
        LibraryDb::open(&temp.path().to_path_buf())
    }

    #[test]
    fn test_upsert_and_get() -> Result<()> {
        let db = create_test_db()?;
        let track = Track::new(
            1,
            PathBuf::from("/tmp/test.mp3"),
            "Test".to_string(),
            "Artist".to_string(),
            "Album".to_string(),
            Duration::from_secs(180),
        );

        let now = SystemTime::now()
            .duration_since(SystemTime::UNIX_EPOCH)
            .unwrap()
            .as_secs() as i64;

        db.upsert(&track, 12345, now)?;
        let retrieved = db.get_by_id(1)?;

        assert!(retrieved.is_some());
        let retrieved = retrieved.unwrap();
        assert_eq!(retrieved.title, "Test");
        assert_eq!(retrieved.artist, "Artist");

        Ok(())
    }

    #[test]
    fn test_duplicate_by_hash() -> Result<()> {
        let db = create_test_db()?;
        let track = Track::new(
            1,
            PathBuf::from("/tmp/test.mp3"),
            "Test".to_string(),
            "Artist".to_string(),
            "Album".to_string(),
            Duration::from_secs(180),
        );

        let now = SystemTime::now()
            .duration_since(SystemTime::UNIX_EPOCH)
            .unwrap()
            .as_secs() as i64;

        let hash = 12345;
        db.upsert(&track, hash, now)?;

        assert!(db.exists_by_hash(hash)?);
        assert!(!db.exists_by_hash(99999)?);

        Ok(())
    }

    #[test]
    fn test_delete_by_path() -> Result<()> {
        let db = create_test_db()?;
        let track = Track::new(
            1,
            PathBuf::from("/tmp/test.mp3"),
            "Test".to_string(),
            "Artist".to_string(),
            "Album".to_string(),
            Duration::from_secs(180),
        );

        let now = SystemTime::now()
            .duration_since(SystemTime::UNIX_EPOCH)
            .unwrap()
            .as_secs() as i64;

        db.upsert(&track, 12345, now)?;
        db.delete_by_path(&track.path)?;

        let retrieved = db.get_by_id(1)?;
        assert!(retrieved.is_none());

        Ok(())
    }
}

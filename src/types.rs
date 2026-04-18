//! Core types for Resonix.

use serde::{Deserialize, Serialize};
use std::collections::VecDeque;
use std::path::PathBuf;
use std::time::Duration;

/// Unique identifier for a track.
pub type TrackId = u64;

/// Represents a single audio track with metadata.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct Track {
    /// Unique identifier
    pub id: TrackId,
    /// File path on disk
    pub path: PathBuf,
    /// Track title
    pub title: String,
    /// Artist name
    pub artist: String,
    /// Album name
    pub album: String,
    /// Duration of the track
    pub duration: Duration,
    /// Track number on album
    pub track_no: Option<u16>,
    /// Year of release
    pub year: Option<u16>,
    /// Genre classification
    pub genre: Option<String>,
    /// Hash of file path + mtime + size for deduplication
    pub file_hash: u64,
}

impl Track {
    /// Creates a new track.
    pub fn new(
        id: TrackId,
        path: PathBuf,
        title: String,
        artist: String,
        album: String,
        duration: Duration,
    ) -> Self {
        Self {
            id,
            path,
            title,
            artist,
            album,
            duration,
            track_no: None,
            year: None,
            genre: None,
            file_hash: 0,
        }
    }

    /// Returns a display string combining artist and title.
    #[allow(dead_code)]
    pub fn display_name(&self) -> String {
        if self.artist.is_empty() {
            self.title.clone()
        } else {
            format!("{} — {}", self.artist, self.title)
        }
    }
}

/// Queue of tracks to be played.
#[derive(Debug, Clone)]
pub struct Queue {
    tracks: VecDeque<TrackId>,
    current: Option<usize>,
}

impl Queue {
    /// Creates a new empty queue.
    pub fn new() -> Self {
        Self {
            tracks: VecDeque::new(),
            current: None,
        }
    }

    /// Returns the currently playing track ID, if any.
    pub fn current_id(&self) -> Option<TrackId> {
        self.current.and_then(|idx| self.tracks.get(idx).copied())
    }

    /// Returns the current index in the queue.
    #[allow(dead_code)]
    pub fn current_index(&self) -> Option<usize> {
        self.current
    }

    /// Advances to the next track and returns its ID.
    pub fn advance(&mut self) -> Option<TrackId> {
        match self.current {
            None => {
                self.current = Some(0);
                self.tracks.front().copied()
            }
            Some(idx) => {
                if idx + 1 < self.tracks.len() {
                    self.current = Some(idx + 1);
                    self.tracks.get(idx + 1).copied()
                } else {
                    None
                }
            }
        }
    }

    /// Returns to the previous track.
    pub fn previous(&mut self) -> Option<TrackId> {
        match self.current {
            None => None,
            Some(idx) => {
                if idx > 0 {
                    self.current = Some(idx - 1);
                    self.tracks.get(idx - 1).copied()
                } else {
                    None
                }
            }
        }
    }

    /// Inserts a track to play next (after current).
    #[allow(dead_code)]
    pub fn insert_next(&mut self, id: TrackId) {
        match self.current {
            None => {
                self.tracks.push_front(id);
                self.current = Some(0);
            }
            Some(idx) => {
                self.tracks.insert(idx + 1, id);
            }
        }
    }

    /// Appends a track to the end of the queue.
    #[allow(dead_code)]
    pub fn append(&mut self, id: TrackId) {
        self.tracks.push_back(id);
        if self.current.is_none() && !self.tracks.is_empty() {
            self.current = Some(0);
        }
    }

    /// Removes a track at the given index.
    #[allow(dead_code)]
    pub fn remove_at(&mut self, idx: usize) -> Option<TrackId> {
        if idx >= self.tracks.len() {
            return None;
        }
        let removed = self.tracks.remove(idx);
        if let Some(current_idx) = self.current {
            if idx < current_idx {
                self.current = Some(current_idx - 1);
            } else if idx == current_idx {
                if current_idx >= self.tracks.len() && current_idx > 0 {
                    self.current = Some(current_idx - 1);
                }
            }
        }
        removed
    }

    /// Returns all track IDs in the queue.
    #[allow(dead_code)]
    pub fn all_ids(&self) -> Vec<TrackId> {
        self.tracks.iter().copied().collect()
    }

    /// Returns the number of tracks in the queue.
    #[allow(dead_code)]
    pub fn len(&self) -> usize {
        self.tracks.len()
    }

    /// Checks if the queue is empty.
    #[allow(dead_code)]
    pub fn is_empty(&self) -> bool {
        self.tracks.is_empty()
    }

    /// Clears the queue.
    #[allow(dead_code)]
    pub fn clear(&mut self) {
        self.tracks.clear();
        self.current = None;
    }

    /// Reorders a track from one position to another.
    #[allow(dead_code)]
    pub fn reorder(&mut self, from: usize, to: usize) -> bool {
        if from >= self.tracks.len() || to >= self.tracks.len() || from == to {
            return false;
        }

        if let Some(track) = self.tracks.remove(from) {
            self.tracks.insert(to, track);
            if let Some(current_idx) = self.current {
                if from == current_idx {
                    self.current = Some(to);
                } else if from < current_idx && to >= current_idx {
                    self.current = Some(current_idx - 1);
                } else if from > current_idx && to < current_idx {
                    self.current = Some(current_idx + 1);
                }
            }
            true
        } else {
            false
        }
    }
}

impl Default for Queue {
    fn default() -> Self {
        Self::new()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_queue_advance() {
        let mut queue = Queue::new();
        queue.append(1);
        queue.append(2);
        queue.append(3);

        assert_eq!(queue.current_id(), Some(1));
        assert_eq!(queue.advance(), Some(2));
        assert_eq!(queue.advance(), Some(3));
        assert_eq!(queue.advance(), None);
    }

    #[test]
    fn test_queue_previous() {
        let mut queue = Queue::new();
        queue.append(1);
        queue.append(2);
        queue.append(3);
        queue.current = Some(2);

        assert_eq!(queue.previous(), Some(2));
        assert_eq!(queue.previous(), Some(1));
        assert_eq!(queue.previous(), None);
    }

    #[test]
    fn test_queue_insert_next() {
        let mut queue = Queue::new();
        queue.append(1);
        queue.append(3);
        queue.insert_next(2);

        assert_eq!(queue.all_ids(), vec![1, 2, 3]);
    }

    #[test]
    fn test_queue_remove_at() {
        let mut queue = Queue::new();
        queue.append(1);
        queue.append(2);
        queue.append(3);
        queue.current = Some(1);

        queue.remove_at(1);  // Remove track 2 at index 1
        assert_eq!(queue.current_id(), Some(3));  // Current index is still 1, now pointing to track 3
    }

    #[test]
    fn test_queue_reorder() {
        let mut queue = Queue::new();
        queue.append(1);
        queue.append(2);
        queue.append(3);
        queue.current = Some(1);  // Currently at track 2

        queue.reorder(0, 2);  // Move track at index 0 to index 2
        // Now: [2, 3, 1], but wait - we moved track 1 from 0 to 2
        // Current was 1, and from (0) < current (1) and to (2) >= current (1)
        // So current should become 1 - 1 = 0
        assert_eq!(queue.all_ids(), vec![2, 3, 1]);
        assert_eq!(queue.current_index(), Some(0));  // Current index should be 0 after the reorder
    }
}

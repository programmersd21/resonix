//! Application state management.

use crate::types::{Queue, Track, TrackId};
use std::time::Duration;

/// The view pane the user is currently focused on.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum FocusPane {
    Artists,
    Tracklist,
}

/// Application state shared across actors.
#[derive(Debug, Clone)]
pub struct AppState {
    // Library
    pub all_tracks: Vec<Track>,
    pub artists: Vec<String>,
    pub selected_artist_idx: usize,
    pub selected_album_idx: usize,

    // Queue
    pub queue: Queue,

    // UI state
    pub focus_pane: FocusPane,
    pub list_offset: usize,
    pub selected_idx: usize,

    // Playback
    pub current_track_id: Option<TrackId>,
    pub is_playing: bool,
    pub current_position: Duration,
    pub volume: f32,

    // Search
    pub search_active: bool,
    pub search_query: String,
    pub search_results: Vec<TrackId>,

    // Modal state
    pub show_help: bool,
    pub show_scanning: bool,

    // Terminal size
    pub terminal_width: u16,
    pub terminal_height: u16,
}

impl Default for AppState {
    fn default() -> Self {
        Self {
            all_tracks: Vec::new(),
            artists: Vec::new(),
            selected_artist_idx: 0,
            selected_album_idx: 0,
            queue: Queue::new(),
            focus_pane: FocusPane::Tracklist,
            list_offset: 0,
            selected_idx: 0,
            current_track_id: None,
            is_playing: false,
            current_position: Duration::ZERO,
            volume: 0.7,
            search_active: false,
            search_query: String::new(),
            search_results: Vec::new(),
            show_help: false,
            show_scanning: false,
            terminal_width: 80,
            terminal_height: 24,
        }
    }
}

impl AppState {
    /// Creates a new app state.
    pub fn new() -> Self {
        Self::default()
    }

    /// Clamps the volume to [0.0, 1.0].
    pub fn clamp_volume(&mut self) {
        self.volume = self.volume.clamp(0.0, 1.0);
    }

    /// Increases volume by a small step.
    pub fn increase_volume(&mut self) {
        self.volume += 0.05;
        self.clamp_volume();
    }

    /// Decreases volume by a small step.
    pub fn decrease_volume(&mut self) {
        self.volume -= 0.05;
        self.clamp_volume();
    }

    /// Moves selection up in the current pane.
    pub fn selection_up(&mut self) {
        if self.selected_idx > 0 {
            self.selected_idx -= 1;
        }
    }

    /// Moves selection down in the current pane.
    pub fn selection_down(&mut self, max: usize) {
        if self.selected_idx < max.saturating_sub(1) {
            self.selected_idx += 1;
        }
    }

    /// Returns the number of visible items in the current list context.
    pub fn visible_count(&self) -> usize {
        match self.focus_pane {
            FocusPane::Artists => self.artists.len(),
            FocusPane::Tracklist => self.all_tracks.len(),
        }
    }

    /// Moves to the top of the current list.
    pub fn go_home(&mut self) {
        self.selected_idx = 0;
        self.list_offset = 0;
    }

    /// Moves to the bottom of the current list.
    pub fn go_end(&mut self) {
        let count = self.visible_count();
        if count > 0 {
            self.selected_idx = count - 1;
        }
    }

    /// Advances to the next pane.
    pub fn next_pane(&mut self) {
        self.focus_pane = match self.focus_pane {
            FocusPane::Artists => FocusPane::Tracklist,
            FocusPane::Tracklist => FocusPane::Artists,
        };
        self.selected_idx = 0;
    }

    /// Clears search results.
    pub fn clear_search(&mut self) {
        self.search_active = false;
        self.search_query.clear();
        self.search_results.clear();
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_state_volume_clamp() {
        let mut state = AppState::new();
        state.volume = 2.0;
        state.clamp_volume();
        assert_eq!(state.volume, 1.0);
    }

    #[test]
    fn test_state_increase_volume() {
        let mut state = AppState::new();
        let initial = state.volume;
        state.increase_volume();
        assert!(state.volume > initial);
    }

    #[test]
    fn test_state_decrease_volume() {
        let mut state = AppState::new();
        let initial = state.volume;
        state.decrease_volume();
        assert!(state.volume < initial);
    }

    #[test]
    fn test_state_selection_navigation() {
        let mut state = AppState::new();
        state.all_tracks = vec![
            Track::new(1, "a.mp3".into(), "A".into(), "B".into(), "C".into(), Duration::ZERO),
            Track::new(2, "b.mp3".into(), "D".into(), "E".into(), "F".into(), Duration::ZERO),
        ];

        assert_eq!(state.selected_idx, 0);
        state.selection_down(2);
        assert_eq!(state.selected_idx, 1);
        state.selection_up();
        assert_eq!(state.selected_idx, 0);
    }

    #[test]
    fn test_state_next_pane() {
        let mut state = AppState::new();
        assert_eq!(state.focus_pane, FocusPane::Tracklist);
        state.next_pane();
        assert_eq!(state.focus_pane, FocusPane::Artists);
        state.next_pane();
        assert_eq!(state.focus_pane, FocusPane::Tracklist);
    }
}

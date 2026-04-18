//! Application core and event loop.

pub mod state;

pub use state::AppState;

use crate::error::Result;
use crate::events::{AppEvent, AudioEvent, Command, InputEvent, LibraryEvent};
use crate::library::db::LibraryDb;
use crate::types::TrackId;
use crossbeam_channel::{Receiver, Sender};
use std::path::PathBuf;
use std::sync::Arc;
use parking_lot::RwLock;

/// The main application coordinator.
pub struct App {
    state: Arc<RwLock<AppState>>,
    db: Arc<LibraryDb>,
    rx_app: Receiver<AppEvent>,
    tx_cmd: Sender<Command>,
}

impl App {
    /// Creates a new application instance.
    pub fn new(
        db: Arc<LibraryDb>,
        rx_app: Receiver<AppEvent>,
        tx_cmd: Sender<Command>,
    ) -> Result<Self> {
        Ok(Self {
            state: Arc::new(RwLock::new(AppState::new())),
            db,
            rx_app,
            tx_cmd,
        })
    }

    /// Returns a clone of the app state for rendering.
    pub fn state_snapshot(&self) -> AppState {
        self.state.read().clone()
    }

    /// Updates the app state.
    fn update_state<F>(&self, f: F)
    where
        F: FnOnce(&mut AppState),
    {
        f(&mut self.state.write());
    }

    /// Looks up a track path by ID.
    fn track_path(&self, track_id: TrackId) -> Option<PathBuf> {
        self.state
            .read()
            .all_tracks
            .iter()
            .find(|track| track.id == track_id)
            .map(|track| track.path.clone())
    }

    /// Processes an input event.
    fn handle_input(&self, event: InputEvent) {
        match event {
            InputEvent::Play => {
                let mut state = self.state.write();
                
                // If queue is empty or no current track, try to add selected track from library
                if state.queue.is_empty() && !state.all_tracks.is_empty() {
                    if state.selected_idx < state.all_tracks.len() {
                        let track_id = state.all_tracks[state.selected_idx].id;
                        state.queue.append(track_id);
                        tracing::info!("Added track {} to queue", track_id);
                    }
                }
                
                // Now play the current track in queue
                if let Some(track_id) = state.queue.current_id() {
                    if let Some(path) = state.all_tracks.iter().find(|t| t.id == track_id).map(|t| t.path.clone()) {
                        tracing::info!("Playing track: {}", track_id);
                        drop(state); // Release lock before sending
                        let _ = self.tx_cmd.send(Command::Play { track_id, path });
                    } else {
                        tracing::warn!("Track path not found for track id {}", track_id);
                    }
                } else {
                    tracing::warn!("No track to play");
                }
            }
            InputEvent::Pause => {
                let _ = self.tx_cmd.send(Command::Pause);
            }
            InputEvent::Stop => {
                let _ = self.tx_cmd.send(Command::Stop);
            }
            InputEvent::Next => {
                self.update_state(|state| {
                    if state.queue.advance().is_some() {
                        state.is_playing = true;
                    }
                });
            }
            InputEvent::Previous => {
                self.update_state(|state| {
                    state.queue.previous();
                });
            }
            InputEvent::VolumeUp => {
                self.update_state(|state| {
                    state.increase_volume();
                    let _ = self.tx_cmd.send(Command::SetVolume(state.volume));
                });
            }
            InputEvent::VolumeDown => {
                self.update_state(|state| {
                    state.decrease_volume();
                    let _ = self.tx_cmd.send(Command::SetVolume(state.volume));
                });
            }
            InputEvent::Up => {
                self.update_state(|state| {
                    state.selection_up();
                });
            }
            InputEvent::Down => {
                self.update_state(|state| {
                    let max = state.visible_count();
                    state.selection_down(max);
                });
            }
            InputEvent::Home => {
                self.update_state(|state| {
                    state.go_home();
                });
            }
            InputEvent::End => {
                self.update_state(|state| {
                    state.go_end();
                });
            }
            InputEvent::CycleFocus => {
                self.update_state(|state| {
                    state.next_pane();
                });
            }
            InputEvent::Search => {
                self.update_state(|state| {
                    state.search_active = true;
                    state.search_query.clear();
                });
            }
            InputEvent::Help => {
                self.update_state(|state| {
                    state.show_help = !state.show_help;
                });
            }
            InputEvent::Rescan => {
                self.update_state(|state| {
                    state.show_scanning = true;
                });
            }
            InputEvent::Quit | InputEvent::ForceQuit => {
                let _ = self.tx_cmd.send(Command::Quit);
            }
            _ => {}
        }
    }

    /// Processes an audio event.
    fn handle_audio(&self, event: AudioEvent) {
        match event {
            AudioEvent::TrackStarted(track_id) => {
                self.update_state(|state| {
                    state.current_track_id = Some(track_id);
                    state.is_playing = true;
                });
            }
            AudioEvent::TrackFinished(finished_track_id) => {
                let next_track = {
                    let mut state = self.state.write();
                    if let Some(next_id) = state.queue.advance() {
                        state.is_playing = true;
                        state.current_track_id = None;
                        Some(next_id)
                    } else {
                        state.is_playing = false;
                        state.current_track_id = None;
                        None
                    }
                };

                if let Some(next_id) = next_track {
                    if let Some(path) = self.track_path(next_id) {
                        let _ = self.tx_cmd.send(Command::Play { track_id: next_id, path });
                    } else {
                        tracing::warn!("Next track path not found for track id {}", next_id);
                    }
                }
            }
            AudioEvent::PositionChanged(pos) => {
                self.update_state(|state| {
                    state.current_position = pos;
                });
            }
            AudioEvent::Error(err) => {
                tracing::error!("Audio error: {}", err);
            }
        }
    }

    /// Processes a library event.
    fn handle_library(&self, event: LibraryEvent) {
        match event {
            LibraryEvent::ScanStarted => {
                self.update_state(|state| {
                    state.show_scanning = true;
                });
            }
            LibraryEvent::ScanProgress { scanned: _, total: _ } => {
                // Update could be shown in UI
            }
            LibraryEvent::ScanComplete => {
                let tracks = match self.db.get_all() {
                    Ok(t) => t,
                    Err(e) => {
                        tracing::error!("Failed to load tracks: {}", e);
                        Vec::new()
                    }
                };

                self.update_state(|state| {
                    state.all_tracks = tracks;
                    state.show_scanning = false;
                });
            }
        }
    }

    /// Processes a single event with a timeout. Returns true if should quit, false otherwise.
    pub fn process_one_event(&self, timeout: std::time::Duration) -> Result<bool> {
        match self.rx_app.recv_timeout(timeout) {
            Ok(AppEvent::Input(event)) => {
                if matches!(event, InputEvent::Quit | InputEvent::ForceQuit) {
                    return Ok(true);
                }
                self.handle_input(event);
                Ok(false)
            }
            Ok(AppEvent::Audio(event)) => {
                self.handle_audio(event);
                Ok(false)
            }
            Ok(AppEvent::Library(event)) => {
                self.handle_library(event);
                Ok(false)
            }
            Ok(AppEvent::Tick) => {
                // Rendering is handled separately
                Ok(false)
            }
            Err(crossbeam_channel::RecvTimeoutError::Disconnected) => {
                tracing::info!("App channel disconnected");
                Ok(true)
            }
            Err(crossbeam_channel::RecvTimeoutError::Timeout) => {
                Ok(false)
            }
        }
    }
}

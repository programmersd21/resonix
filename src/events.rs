//! Event types for message passing between actors.

use crate::types::TrackId;
use std::path::PathBuf;
use std::time::Duration;
use thiserror::Error;

/// Commands sent to the audio actor.
#[derive(Debug, Clone)]
pub enum Command {
    /// Start playing a specific track with its file path
    Play { track_id: TrackId, path: PathBuf },
    /// Pause playback
    Pause,
    /// Resume playback
    Resume,
    /// Stop playback and clear
    Stop,
    /// Seek to a position in the current track
    Seek(Duration),
    /// Set volume (0.0 to 1.0)
    SetVolume(f32),
    /// Add a track to the queue
    QueueAdd(TrackId),
    /// Remove a track from the queue at the given index
    QueueRemove(usize),
    /// Reorder a track in the queue
    QueueReorder { from: usize, to: usize },
    /// Shutdown the audio actor and quit the application
    Quit,
}

/// Events emitted by the audio actor.
#[derive(Debug, Clone)]
pub enum AudioEvent {
    /// A track started playing
    TrackStarted(TrackId),
    /// A track finished playing
    TrackFinished(TrackId),
    /// Playback position changed
    PositionChanged(Duration),
    /// An error occurred during playback
    Error(AudioError),
}

/// Audio-specific error types.
#[derive(Error, Debug, Clone)]
pub enum AudioError {
    #[error("Failed to open file: {0}")]
    FileOpen(String),

    #[error("Failed to decode audio: {0}")]
    DecodeFailed(String),

    #[error("Audio playback failed: {0}")]
    PlaybackFailed(String),

    #[error("Seek failed: {0}")]
    SeekFailed(String),

    #[error("Unknown error: {0}")]
    Unknown(String),
}

impl AudioError {
    /// Creates an audio error from a string.
    pub fn new(msg: impl Into<String>) -> Self {
        AudioError::Unknown(msg.into())
    }
}

/// Events emitted by the library scanner actor.
#[derive(Debug, Clone)]
pub enum LibraryEvent {
    /// Library scan has started
    ScanStarted,
    /// Scan progress update
    ScanProgress { scanned: usize, total: usize },
    /// Library scan completed
    ScanComplete,
}

/// All application events.
#[derive(Debug, Clone)]
pub enum AppEvent {
    /// Input event from the user
    Input(InputEvent),
    /// Event from the audio subsystem
    Audio(AudioEvent),
    /// Event from the library scanner
    Library(LibraryEvent),
    /// Tick for UI rendering
    Tick,
}

/// Input events from keyboard and mouse.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum InputEvent {
    // Navigation
    Up,
    Down,
    Left,
    Right,
    Home,
    End,
    PageUp,
    PageDown,

    // Playback control
    Play,
    Pause,
    Stop,
    Next,
    Previous,

    // Queue management
    Add,
    Remove,

    // Volume
    VolumeUp,
    VolumeDown,

    // Seeking
    SeekForward,
    SeekBackward,

    // Navigation
    FocusLeft,
    FocusRight,
    CycleFocus,

    // Search
    Search,
    CancelSearch,

    // UI
    Help,
    Rescan,
    Quit,
    ForceQuit,

    // Other
    Unknown,
}

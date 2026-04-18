//! Error types for Resonix.

use std::path::PathBuf;
use thiserror::Error;

/// Resonix error type.
#[derive(Error, Debug)]
pub enum Error {
    #[error("IO error: {0}")]
    Io(#[from] std::io::Error),

    #[error("Database error: {0}")]
    Database(#[from] rusqlite::Error),

    #[error("Audio decode error: {0}")]
    AudioDecode(String),

    #[error("Audio playback error: {0}")]
    AudioPlayback(String),

    #[error("Configuration error: {0}")]
    Config(String),

    #[error("Track not found: {0}")]
    TrackNotFound(u64),

    #[error("File not found: {0}")]
    FileNotFound(PathBuf),

    #[error("Invalid metadata: {0}")]
    InvalidMetadata(String),

    #[error("Channel send error")]
    ChannelSend,

    #[error("Channel receive error")]
    ChannelReceive,

    #[error("Serialization error: {0}")]
    Serialization(String),

    #[error("Lofty metadata error: {0}")]
    Lofty(String),

    #[error("Other error: {0}")]
    Other(String),
}

/// Result type for Resonix operations.
pub type Result<T> = std::result::Result<T, Error>;

impl From<toml::de::Error> for Error {
    fn from(e: toml::de::Error) -> Self {
        Error::Config(e.to_string())
    }
}

impl From<toml::ser::Error> for Error {
    fn from(e: toml::ser::Error) -> Self {
        Error::Config(e.to_string())
    }
}

impl From<lofty::error::LoftyError> for Error {
    fn from(e: lofty::error::LoftyError) -> Self {
        Error::Lofty(e.to_string())
    }
}

impl From<crate::events::AudioError> for Error {
    fn from(e: crate::events::AudioError) -> Self {
        Error::AudioDecode(e.to_string())
    }
}

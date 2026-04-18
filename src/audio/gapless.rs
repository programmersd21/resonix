//! Gapless playback support.

use std::time::Duration;

/// Information about pre-buffered audio for gapless playback.
#[derive(Debug, Clone)]
pub struct GaplessBuffer {
    /// Whether the buffer is ready
    pub ready: bool,
    /// Duration of buffered audio
    pub duration: Duration,
}

impl GaplessBuffer {
    /// Creates a new gapless buffer.
    pub fn new() -> Self {
        Self {
            ready: false,
            duration: Duration::ZERO,
        }
    }

    /// Checks if we should start pre-buffering the next track.
    /// Returns true if current track has 3 seconds or less remaining.
    pub fn should_prebuffer(remaining: Duration) -> bool {
        remaining <= Duration::from_secs(3)
    }

    /// Checks if the buffer has enough data (2 seconds).
    pub fn is_ready(&self) -> bool {
        self.duration >= Duration::from_secs(2)
    }
}

impl Default for GaplessBuffer {
    fn default() -> Self {
        Self::new()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_should_prebuffer() {
        assert!(!GaplessBuffer::should_prebuffer(Duration::from_secs(4)));
        assert!(GaplessBuffer::should_prebuffer(Duration::from_secs(3)));
        assert!(GaplessBuffer::should_prebuffer(Duration::from_secs(1)));
    }

    #[test]
    fn test_gapless_buffer_ready() {
        let mut buf = GaplessBuffer::new();
        assert!(!buf.is_ready());

        buf.duration = Duration::from_secs(2);
        assert!(buf.is_ready());
    }
}

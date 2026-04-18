//! Audio decoding and playback utilities.

use crate::error::{Error, Result};
use rodio::decoder::Decoder;
use rodio::source::Source;
use std::fs::File;
use std::io::BufReader;
use std::path::PathBuf;

/// Decodes an audio file and returns a rodio source.
pub fn decode_file(path: &PathBuf) -> Result<(Box<dyn Source<Item = f32> + Send>, u64)> {
    let file = File::open(path)
        .map_err(|e| Error::AudioDecode(format!("Cannot open file {}: {}", path.display(), e)))?;
    let reader = BufReader::new(file);

    let decoder = Decoder::new(reader)
        .map_err(|e| Error::AudioDecode(format!("Failed to decode {}: {}", path.display(), e)))?;

    let sample_rate = decoder.sample_rate() as u64;
    let source = decoder.convert_samples();

    Ok((Box::new(source), sample_rate))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_decode_nonexistent_file() {
        let path = PathBuf::from("/nonexistent/file.mp3");
        let result = decode_file(&path);
        assert!(result.is_err());
    }
}

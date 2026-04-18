//! Audio playback subsystem.

pub mod decoder;
pub mod gapless;

use crate::error::Result;
use crate::events::{AudioEvent, Command};
use crate::types::TrackId;
use crossbeam_channel::{Receiver, Sender};
use std::sync::Arc;
use std::sync::atomic::{AtomicBool, Ordering};
use std::thread;
use std::time::{Duration, Instant};

/// The audio actor that manages playback.
pub struct AudioActor {
    rx: Receiver<Command>,
    tx: Sender<AudioEvent>,
    volume: f32,
    is_paused: Arc<AtomicBool>,
}

impl AudioActor {
    /// Creates a new audio actor.
    pub fn new(rx: Receiver<Command>, tx: Sender<AudioEvent>) -> Self {
        Self {
            rx,
            tx,
            volume: 0.7,
            is_paused: Arc::new(AtomicBool::new(false)),
        }
    }

    /// Runs the audio actor loop.
    pub fn run(mut self) -> Result<()> {
        let (_stream, stream_handle) = rodio::OutputStream::try_default()
            .map_err(|e| crate::error::Error::Other(e.to_string()))?;

        let sink = rodio::Sink::try_new(&stream_handle)
            .map_err(|e| crate::error::Error::Other(e.to_string()))?;

        sink.set_volume(self.volume);

        let mut current_track: Option<TrackId> = None;
        let mut track_started_at: Option<Instant> = None;

        loop {
            match self.rx.recv_timeout(Duration::from_millis(100)) {
                Ok(Command::Play { track_id, path }) => {
                    tracing::debug!("Audio: Play track {} ({})", track_id, path.display());
                    sink.clear();

                    match decoder::decode_file(&path) {
                        Ok((source, _sample_rate)) => {
                            sink.append(source);
                            sink.play();
                            current_track = Some(track_id);
                            track_started_at = Some(Instant::now());
                            let _ = self.tx.send(AudioEvent::TrackStarted(track_id));
                        }
                        Err(e) => {
                            tracing::error!("Failed to decode audio: {}", e);
                            let _ = self.tx.send(AudioEvent::Error(
                                crate::events::AudioError::DecodeFailed(e.to_string()),
                            ));
                        }
                    }
                }
                Ok(Command::Pause) => {
                    tracing::debug!("Audio: Pause");
                    sink.pause();
                    self.is_paused.store(true, Ordering::Relaxed);
                }
                Ok(Command::Resume) => {
                    tracing::debug!("Audio: Resume");
                    sink.play();
                    self.is_paused.store(false, Ordering::Relaxed);
                }
                Ok(Command::Stop) => {
                    tracing::debug!("Audio: Stop");
                    sink.stop();
                    current_track = None;
                    track_started_at = None;
                    self.is_paused.store(false, Ordering::Relaxed);
                }
                Ok(Command::SetVolume(vol)) => {
                    let clamped = vol.clamp(0.0, 1.0);
                    self.volume = clamped;
                    sink.set_volume(clamped);
                    tracing::debug!("Audio: Set volume to {}", clamped);
                }
                Ok(Command::Seek(_duration)) => {
                    tracing::debug!("Audio: Seek (not yet implemented)");
                }
                Ok(Command::QueueAdd(_id)) => {
                    tracing::debug!("Audio: Queue add (handled by app)");
                }
                Ok(Command::QueueRemove(_idx)) => {
                    tracing::debug!("Audio: Queue remove (handled by app)");
                }
                Ok(Command::QueueReorder { from: _, to: _ }) => {
                    tracing::debug!("Audio: Queue reorder (handled by app)");
                }
                Ok(Command::Quit) => {
                    tracing::info!("Audio: Quit");
                    sink.stop();
                    current_track = None;
                    track_started_at = None;
                    break;
                }
                Err(crossbeam_channel::RecvTimeoutError::Timeout) => {
                    if let Some(track_id) = current_track {
                        if sink.empty() {
                            tracing::debug!("Audio: Track finished {}", track_id);
                            current_track = None;
                            track_started_at = None;
                            let _ = self.tx.send(AudioEvent::TrackFinished(track_id));
                        }
                    }
                }
                Err(crossbeam_channel::RecvTimeoutError::Disconnected) => {
                    tracing::info!("Audio actor channel disconnected");
                    break;
                }
            }
        }

        Ok(())
    }
}

/// Spawns the audio actor in a dedicated thread.
pub fn spawn_audio_actor(
    rx: Receiver<Command>,
    tx: Sender<AudioEvent>,
) -> std::thread::JoinHandle<Result<()>> {
    thread::spawn(move || {
        let actor = AudioActor::new(rx, tx);
        actor.run()
    })
}

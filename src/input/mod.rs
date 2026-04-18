//! Input handling and keyboard event processing.

pub mod keymap;

pub use keymap::KeyMap;

use crate::events::{AppEvent, InputEvent};
use crossbeam_channel::Sender;
use crossterm::event;
use std::thread;

/// Spawns the input reader thread.
pub fn spawn_input_thread(
    keymap: KeyMap,
    tx_app: Sender<AppEvent>,
) -> thread::JoinHandle<()> {
    thread::spawn(move || {
        loop {
            match event::read() {
                Ok(event::Event::Key(key)) => {
                    let input_event = keymap.map_key(key);

                    match input_event {
                        InputEvent::Quit => {
                            let _ = tx_app.send(AppEvent::Input(InputEvent::Quit));
                            break;
                        }
                        InputEvent::ForceQuit => {
                            let _ = tx_app.send(AppEvent::Input(InputEvent::ForceQuit));
                            break;
                        }
                        _ => {
                            let _ = tx_app.send(AppEvent::Input(input_event));
                        }
                    }
                }
                Ok(event::Event::Resize(_, _)) => {
                    // Handle resize if needed
                }
                Err(_) => {
                    break;
                }
                _ => {}
            }
        }
    })
}

/// Spawns a tick generator thread for UI refresh.
pub fn spawn_tick_thread(tx: Sender<AppEvent>, interval_ms: u64) -> thread::JoinHandle<()> {
    thread::spawn(move || {
        loop {
            thread::sleep(std::time::Duration::from_millis(interval_ms));
            let _ = tx.send(AppEvent::Tick);
        }
    })
}

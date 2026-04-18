//! Resonix — A professional, keyboard-first terminal music player.

mod app;
mod audio;
mod config;
mod error;
mod events;
mod input;
mod library;
mod types;
mod ui;

use crate::config::Config;
use crate::error::Result;
use crossbeam_channel::unbounded;
use crossterm::{
    event::DisableMouseCapture,
    execute,
    terminal::{disable_raw_mode, enable_raw_mode, EnterAlternateScreen, LeaveAlternateScreen},
};
use ratatui::Terminal;
use std::io;
use std::panic;
use std::sync::Arc;

/// Terminal guard to ensure cleanup on exit.
struct TerminalGuard;

impl Drop for TerminalGuard {
    fn drop(&mut self) {
        let _ = disable_raw_mode();
        let _ = execute!(io::stdout(), LeaveAlternateScreen, DisableMouseCapture);
    }
}

/// Initializes the logger.
fn init_logger(config: &Config) -> Result<()> {
    use tracing_subscriber::{fmt, prelude::*, EnvFilter};

    let file_appender = tracing_appender::rolling::never(
        config::Config::data_dir().unwrap_or_default(),
        "resonix.log",
    );
    let (non_blocking, _guard) = tracing_appender::non_blocking(file_appender);

    let filter = EnvFilter::try_from_default_env()
        .unwrap_or_else(|_| EnvFilter::new(&config.log_level));

    tracing_subscriber::registry()
        .with(filter)
        .with(
            fmt::layer()
                .with_writer(non_blocking)
                .with_ansi(false)
                .with_line_number(true),
        )
        .init();

    Ok(())
}

/// Installs a panic hook to restore the terminal before panicking.
fn install_panic_hook() {
    let default_hook = panic::take_hook();
    panic::set_hook(Box::new(move |info| {
        let _ = disable_raw_mode();
        let _ = execute!(io::stdout(), LeaveAlternateScreen, DisableMouseCapture);
        default_hook(info);
    }));
}

/// Main application entry point.
#[tokio::main]
async fn main() -> Result<()> {
    install_panic_hook();

    // Load configuration
    let config = Arc::new(Config::load()?);

    // Initialize logging
    init_logger(&config)?;

    tracing::info!("Starting Resonix");

    // Open database
    let db_path = Config::database_path()?;
    let db = Arc::new(library::db::LibraryDb::open(&db_path)?);

    // Setup terminal
    enable_raw_mode()?;
    let mut stdout = io::stdout();
    execute!(
        stdout,
        EnterAlternateScreen,
        crossterm::event::EnableMouseCapture
    )?;
    let backend = ratatui::backend::CrosstermBackend::new(stdout);
    let mut terminal = Terminal::new(backend)?;
    let _guard = TerminalGuard;

    // Create message channels
    let (tx_app, rx_app) = unbounded();
    let (tx_cmd, rx_cmd) = unbounded();
    let (tx_audio, rx_audio) = unbounded();
    let (tx_lib, rx_lib) = unbounded();

    // Spawn actors
    let _input_thread = input::spawn_input_thread(config.keybindings.clone(), tx_app.clone());
    let _tick_thread = input::spawn_tick_thread(tx_app.clone(), 16); // 60 FPS
    let _audio_thread = audio::spawn_audio_actor(rx_cmd, tx_audio);

    // Start library scanner
    let config_clone = config.clone();
    let db_path_clone = db_path.clone();
    let tx_lib_clone = tx_lib.clone();
    tokio::spawn(async move {
        if let Err(e) = library::run_library_scanner(config_clone, db_path_clone, tx_lib_clone).await {
            tracing::error!("Library scanner error: {}", e);
        }
    });

    // Forward library events to app
    let tx_app_clone = tx_app.clone();
    std::thread::spawn(move || {
        loop {
            match rx_lib.recv() {
                Ok(lib_event) => {
                    let _ = tx_app_clone.send(events::AppEvent::Library(lib_event));
                }
                Err(_) => break,
            }
        }
    });

    // Forward audio events to app
    let tx_app_clone = tx_app.clone();
    std::thread::spawn(move || {
        loop {
            match rx_audio.recv() {
                Ok(audio_event) => {
                    let _ = tx_app_clone.send(events::AppEvent::Audio(audio_event));
                }
                Err(_) => break,
            }
        }
    });

    // Create app - note: we run the app logic in the main thread to avoid Send issues with LibraryDb
    let mut app = app::App::new(db, rx_app, tx_cmd)?;

    // Main loop: process events and render UI
    loop {
        // Process one app event with a timeout to keep UI responsive
        match app.process_one_event(std::time::Duration::from_millis(16)) {
            Ok(true) => break, // Quit signal
            Ok(false) => {},
            Err(e) => {
                tracing::error!("App error: {}", e);
                break;
            }
        }

        let state = app.state_snapshot();
        ui::UiRenderer::render(&mut terminal, &state)?;
    }

    disable_raw_mode()?;
    execute!(io::stdout(), LeaveAlternateScreen, DisableMouseCapture)?;

    tracing::info!("Resonix shutdown");
    Ok(())
}

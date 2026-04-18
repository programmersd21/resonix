# Resonix

A professional, keyboard-first terminal music player written in Rust.

## Features

- **Keyboard-First**: Vim-like keybindings for efficient navigation
- **Fast & Responsive**: 60 FPS TUI rendering with minimal latency
- **Library Management**: Automatic music directory scanning with metadata indexing
- **Gapless Playback**: Seamless transitions between tracks
- **Fuzzy Search**: Quick track discovery with nucleo
- **Terminal-Native**: Works over SSH, inside containers, no GUI dependencies
- **Configurable**: Custom keybindings via `~/.config/resonix/config.toml`
- **Cross-Platform**: Linux, macOS support

## Installation

### From Source

```bash
cargo install resonix
```

### Development Build

```bash
git clone https://github.com/resonix/resonix.git
cd resonix
cargo build --release
./target/release/resonix
```

## Configuration

Resonix creates a default configuration at `~/.config/resonix/config.toml` on first run.

```toml
music_dirs = ["/home/user/Music"]
volume = 0.7
log_level = "info"

[keybindings]
up = "k"
down = "j"
play = "enter"
quit = "q"

[theme]
accent_color = null
show_album_art = false
```

## Keybindings

### Navigation
- `j/k` - Down/Up
- `h/l` - Left pane/Right pane
- `g/G` - Top/Bottom
- `Ctrl+d/u` - Page down/up
- `Tab` - Cycle panes

### Playback
- `Enter` - Play selected track
- `Space` - Pause/Resume
- `n/p` - Next/Previous
- `s` - Stop

### Volume & Seeking
- `]/[` - Volume up/down
- `./,` - Seek forward/backward (5s)

### Queue & UI
- `a` - Add to queue
- `d` - Remove from queue
- `/` - Search
- `r` - Rescan library
- `?` - Help
- `q` - Quit gracefully
- `Ctrl+C` - Force quit

## Architecture

Resonix uses a strict message-passing architecture with four actors:

- **InputActor**: Captures keyboard events and sends commands
- **AudioActor**: Manages playback via rodio
- **LibraryActor**: Scans and indexes music files
- **UiActor**: Renders the TUI based on AppState

All communication is through crossbeam channels; no shared mutable state except for AppState behind a RwLock.

## Supported Formats

- MP3, FLAC, OGG, M4A, AAC, WAV, Opus, APE, WV

## Database

Resonix maintains a SQLite database of your library at `~/.local/share/resonix/library.db` for fast searching and library browsing.

## Logging

Logs are written to `~/.local/share/resonix/resonix.log` at the configured level (default: `info`).

## Performance

- **60 FPS** rendering with fixed 16ms tick interval
- **Sub-10ms** track metadata parsing per file
- **Parallel** library scanning with 4 concurrent DB writers
- **Zero-copy** track metadata for UI rendering

## Development

### Run Tests

```bash
cargo test
```

### Build Release

```bash
cargo build --release
```

### Format & Lint

```bash
cargo fmt
cargo clippy -- -D warnings
```

## License

MIT

## Contributing

See [CONTRIBUTING.md](CONTRIBUTING.md) for guidelines.

## Roadmap

- [ ] MusicBrainz metadata enhancement
- [ ] Playlist support
- [ ] ReplayGain normalization
- [ ] Lyrics display
- [ ] Album art inline rendering
- [ ] Network audio streaming

## Acknowledgments

Built with:
- [ratatui](https://github.com/ratatui-org/ratatui) - TUI framework
- [rodio](https://github.com/RustAudio/rodio) - Audio playback
- [symphonia](https://github.com/pdeljanov/Symphonia) - Audio decoding
- [tokio](https://github.com/tokio-rs/tokio) - Async runtime

# Contributing to Resonix

Thank you for your interest in contributing to Resonix! We welcome contributions from everyone, whether it's bug reports, feature requests, documentation improvements, or code.

## Code of Conduct

Please read our [CODE_OF_CONDUCT.md](CODE_OF_CONDUCT.md) before contributing.

## Development Setup

### Prerequisites
- Rust 1.70+ (install via [rustup](https://rustup.rs/))
- Git
- A Unix-like terminal (WSL on Windows is fine)

### Building from Source

```bash
git clone https://github.com/resonix/resonix.git
cd resonix

# Build debug binary
cargo build

# Build optimized release binary
cargo build --release

# Run tests
cargo test

# Format code
cargo fmt

# Lint
cargo clippy -- -D warnings
```

## Coding Standards

### Style Guide
- Follow the official [Rust Style Guide](https://doc.rust-lang.org/1.0.0/style/README.html)
- Run `cargo fmt` before committing
- Pass `cargo clippy -- -D warnings` without warnings

### Guidelines
- **Module Organization**: Keep modules focused and under 500 lines when possible
- **Error Handling**: Use the custom `Result<T>` type defined in `src/error.rs` for consistency
- **Documentation**: All public APIs must have doc comments with examples
- **Testing**: Aim for >80% coverage on critical paths (library, audio, UI rendering)

### Commit Messages
Use conventional commits format:
```
feat: add fuzzy search to library
fix: prevent crackling on track transitions
docs: improve README installation section
test: add queue reordering tests
refactor: consolidate UI rendering logic
```

## Project Architecture

Resonix uses a **strict message-passing architecture**:

```
┌─────────────┐
│ InputActor  │ → Keyboard events
└──────┬──────┘
       │
       ├──→ ┌─────────┐
       │    │ AppState│ (Arc<RwLock<>>)
       │    └────┬────┘
       │         │
├──────┴────┼─────┘
│           │
│      ┌────▼─────┐
│      │ UiRenderer│ → Terminal output
│      └──────────┘
│
└──→ ┌──────────────┐ ┌────────────┐
     │ AudioActor   │ │ LibraryActor│
     │ (playback)   │ │ (scanning)  │
     └──────────────┘ └────────────┘
```

**Key Rules**:
- All actors communicate via `crossbeam::channel`
- `AppState` is the single source of truth, guarded by `Arc<RwLock<>>`
- No shared mutable state outside of AppState
- Library scanning runs in `tokio::spawn_blocking`

## Submitting Changes

### Before You Submit

1. **Fork** the repository
2. **Create a feature branch**: `git checkout -b feat/your-feature`
3. **Make changes** and test thoroughly
4. **Format and lint**:
   ```bash
   cargo fmt
   cargo clippy -- -D warnings
   ```
5. **Run tests**: `cargo test`
6. **Check docs build**: `cargo doc --no-deps --open`

### Pull Request Process

1. **Push** your branch to your fork
2. **Open a PR** against `main` with a clear title and description
3. **Describe** what the PR addresses:
   - Bug fix? Link the issue.
   - Feature? Explain the use case.
   - Docs? What was improved?
4. **Wait for CI**: All checks (build, test, lint) must pass
5. **Respond** to review feedback within 48 hours if possible

### PR Requirements
- ✅ Passes `cargo check` (no compilation errors)
- ✅ Passes `cargo test` (all tests pass)
- ✅ Passes `cargo clippy -- -D warnings` (no clippy warnings)
- ✅ Runs `cargo fmt` (code is formatted)
- ✅ Public APIs have doc comments
- ✅ Tests added for new functionality

## Reporting Issues

### Bug Reports
Include:
- Steps to reproduce
- Expected vs. actual behavior
- OS, Rust version, terminal emulator
- Relevant logs from `~/.local/share/resonix/resonix.log`

### Feature Requests
Explain:
- The use case
- Why it matters for Resonix's goals
- Any relevant prior art or alternatives

## Areas for Contribution

### High-Priority
- [ ] Symphonia integration for actual audio decoding (currently placeholder)
- [ ] Playlist support
- [ ] Album art display
- [ ] More metadata sources (MusicBrainz integration)

### Ongoing
- Performance profiling and optimization
- Cross-platform testing (macOS, various Linux distros)
- Documentation and tutorials
- User experience improvements

## Questions?

- **Discussions**: Open a GitHub Discussion for design questions
- **IRC/Chat**: Check the repo for community links
- **Email**: See SECURITY.md for security-related inquiries

---

Thank you for making Resonix better! 🎵

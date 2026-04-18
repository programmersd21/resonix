# Changelog

All notable changes to this project will be documented in this file.

The format is based on [Keep a Changelog](https://keepachangelog.com/en/1.0.0/),
and this project adheres to [Semantic Versioning](https://semver.org/spec/v2.0.0.html).

## [Unreleased]

### Added
- Core terminal UI with 3-pane responsive layout
- Message-passing actor architecture with 4 independent actors
- Library scanning with automatic metadata extraction
- SQLite-backed track database with deduplication
- Vim-like keybindings (configurable)
- 60 FPS TUI rendering
- Configuration system via `~/.config/resonix/config.toml`
- Logging to `~/.local/share/resonix/resonix.log`

### Fixed
- Fixed lofty trait imports for metadata extraction
- Fixed Queue logic for track reordering
- Fixed UI widget rendering for Unicode characters
- Fixed file hash consistency across platforms

### Changed
- Simplified audio decoder to avoid symphonia complexity (placeholder)
- Moved app logic to main thread to resolve Send/Sync issues with rusqlite
- Updated ratatui to use `area()` instead of deprecated `size()`

### Known Limitations
- Audio decoder is currently a silence placeholder (full symphonia integration pending)
- Search functionality framework in place, nucleo integration pending
- Album art display not yet implemented
- Playlist support not yet implemented

## [0.1.0] - 2026-04-18

### Added
- Initial release
- Resonix 0.1.0 with core music player functionality
- Terminal UI with artist/album/track browsing
- SQLite library database
- Configuration file support
- Logging infrastructure
- CI/CD workflows

### Initial Features
- ✅ Keyboard navigation (Vim-like)
- ✅ Library scanning and indexing
- ✅ Volume control
- ✅ Track seeking
- ✅ Queue management
- ✅ Cross-platform support (Linux, macOS)

---

## Release Notes Format

For each release, update this file:

```markdown
## [VERSION] - YYYY-MM-DD

### Added
- New feature X
- New feature Y

### Fixed
- Bug fix A
- Bug fix B

### Changed
- Behavior change X
- API change Y

### Deprecated
- Deprecated feature Z (will be removed in X.X.X)

### Removed
- Removed feature A

### Security
- Security fix for vulnerability X
```

---

**Legend**:
- `Added` for new features.
- `Changed` for changes in existing functionality.
- `Deprecated` for soon-to-be removed features.
- `Removed` for now removed features.
- `Fixed` for any bug fixes.
- `Security` in case of vulnerabilities.

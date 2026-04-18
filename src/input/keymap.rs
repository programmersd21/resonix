//! Keyboard mappings configuration.

use crate::events::InputEvent;
use crossterm::event::{KeyCode, KeyEvent, KeyModifiers};
use serde::{Deserialize, Serialize};

/// Keyboard configuration.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct KeyMap {
    // Navigation
    pub up: String,
    pub down: String,
    pub left: String,
    pub right: String,
    pub home: String,
    pub end: String,
    pub page_up: String,
    pub page_down: String,

    // Playback
    pub play: String,
    pub pause: String,
    pub stop: String,
    pub next: String,
    pub previous: String,

    // Queue
    pub add: String,
    pub remove: String,

    // Volume
    pub volume_up: String,
    pub volume_down: String,

    // Seeking
    pub seek_forward: String,
    pub seek_backward: String,

    // UI
    pub focus_left: String,
    pub focus_right: String,
    pub cycle_focus: String,
    pub search: String,
    pub help: String,
    pub rescan: String,
    pub quit: String,
    pub force_quit: String,
}

impl Default for KeyMap {
    fn default() -> Self {
        Self {
            // Navigation
            up: "k".to_string(),
            down: "j".to_string(),
            left: "h".to_string(),
            right: "l".to_string(),
            home: "g".to_string(),
            end: "G".to_string(),
            page_up: "ctrl-u".to_string(),
            page_down: "ctrl-d".to_string(),

            // Playback
            play: "enter".to_string(),
            pause: "space".to_string(),
            stop: "s".to_string(),
            next: "n".to_string(),
            previous: "p".to_string(),

            // Queue
            add: "a".to_string(),
            remove: "d".to_string(),

            // Volume
            volume_up: "]".to_string(),
            volume_down: "[".to_string(),

            // Seeking
            seek_forward: ".".to_string(),
            seek_backward: ",".to_string(),

            // UI
            focus_left: "h".to_string(),
            focus_right: "l".to_string(),
            cycle_focus: "tab".to_string(),
            search: "/".to_string(),
            help: "?".to_string(),
            rescan: "r".to_string(),
            quit: "q".to_string(),
            force_quit: "ctrl-c".to_string(),
        }
    }
}

impl KeyMap {
    /// Maps a crossterm KeyEvent to an InputEvent using this key configuration.
    pub fn map_key(&self, key: KeyEvent) -> InputEvent {
        let key_str = self.key_event_to_string(key);

        // Navigation
        if key_str == self.up {
            return InputEvent::Up;
        }
        if key_str == self.down {
            return InputEvent::Down;
        }
        if key_str == self.left {
            return InputEvent::Left;
        }
        if key_str == self.right {
            return InputEvent::Right;
        }
        if key_str == self.home {
            return InputEvent::Home;
        }
        if key_str == self.end {
            return InputEvent::End;
        }
        if key_str == self.page_up {
            return InputEvent::PageUp;
        }
        if key_str == self.page_down {
            return InputEvent::PageDown;
        }

        // Playback
        if key_str == self.play {
            return InputEvent::Play;
        }
        if key_str == self.pause {
            return InputEvent::Pause;
        }
        if key_str == self.stop {
            return InputEvent::Stop;
        }
        if key_str == self.next {
            return InputEvent::Next;
        }
        if key_str == self.previous {
            return InputEvent::Previous;
        }

        // Queue
        if key_str == self.add {
            return InputEvent::Add;
        }
        if key_str == self.remove {
            return InputEvent::Remove;
        }

        // Volume
        if key_str == self.volume_up {
            return InputEvent::VolumeUp;
        }
        if key_str == self.volume_down {
            return InputEvent::VolumeDown;
        }

        // Seeking
        if key_str == self.seek_forward {
            return InputEvent::SeekForward;
        }
        if key_str == self.seek_backward {
            return InputEvent::SeekBackward;
        }

        // UI
        if key_str == self.cycle_focus {
            return InputEvent::CycleFocus;
        }
        if key_str == self.search {
            return InputEvent::Search;
        }
        if key_str == self.help {
            return InputEvent::Help;
        }
        if key_str == self.rescan {
            return InputEvent::Rescan;
        }
        if key_str == self.quit {
            return InputEvent::Quit;
        }
        if key_str == self.force_quit {
            return InputEvent::ForceQuit;
        }

        InputEvent::Unknown
    }

    /// Converts a crossterm KeyEvent to a string representation.
    fn key_event_to_string(&self, key: KeyEvent) -> String {
        let mut result = String::new();

        if key.modifiers.contains(KeyModifiers::CONTROL) {
            result.push_str("ctrl-");
        }
        if key.modifiers.contains(KeyModifiers::ALT) {
            result.push_str("alt-");
        }
        if key.modifiers.contains(KeyModifiers::SHIFT) {
            result.push_str("shift-");
        }

        match key.code {
            KeyCode::Char(c) => result.push_str(&c.to_lowercase().to_string()),
            KeyCode::F(n) => result.push_str(&format!("f{}", n)),
            KeyCode::Backspace => result.push_str("backspace"),
            KeyCode::Enter => result.push_str("enter"),
            KeyCode::Left => result.push_str("left"),
            KeyCode::Right => result.push_str("right"),
            KeyCode::Up => result.push_str("up"),
            KeyCode::Down => result.push_str("down"),
            KeyCode::Home => result.push_str("home"),
            KeyCode::End => result.push_str("end"),
            KeyCode::PageUp => result.push_str("pageup"),
            KeyCode::PageDown => result.push_str("pagedown"),
            KeyCode::Tab => result.push_str("tab"),
            KeyCode::BackTab => result.push_str("shift-tab"),
            KeyCode::Delete => result.push_str("delete"),
            KeyCode::Insert => result.push_str("insert"),
            KeyCode::Esc => result.push_str("esc"),
            _ => result.push_str("unknown"),
        }

        result
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_default_keybindings() {
        let km = KeyMap::default();
        assert_eq!(km.up, "k");
        assert_eq!(km.down, "j");
        assert_eq!(km.play, "enter");
        assert_eq!(km.quit, "q");
    }

    #[test]
    fn test_keybinding_toml_roundtrip() {
        let km = KeyMap::default();
        let toml_str = toml::to_string_pretty(&km).expect("Should serialize");
        let parsed: KeyMap = toml::from_str(&toml_str).expect("Should deserialize");
        assert_eq!(parsed.up, km.up);
        assert_eq!(parsed.down, km.down);
    }
}

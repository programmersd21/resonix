//! Custom UI widgets and utilities.

use ratatui::{
    prelude::*,
    widgets::{Block, Borders},
};

/// Braille characters for sub-character progress bars.
#[allow(dead_code)]
const BRAILLE_CHARS: &[char] = &['▏', '▎', '▍', '▌', '▋', '▊', '▉', '█'];

/// Renders a braille progress bar.
#[allow(dead_code)]
pub fn render_braille_bar(width: u16, filled_ratio: f32) -> String {
    let filled_ratio = filled_ratio.clamp(0.0, 1.0);
    let total_eighths = (width as f32 * 8.0 * filled_ratio) as usize;

    let full_chars = total_eighths / 8;
    let remainder = total_eighths % 8;

    let mut result = String::new();

    // Add full characters
    for _ in 0..full_chars {
        result.push('█');
    }

    // Add partial character if needed
    if full_chars < width as usize {
        if remainder > 0 {
            result.push(BRAILLE_CHARS[remainder - 1]);
        }

        // Add empty space
        for _ in (full_chars + if remainder > 0 { 1 } else { 0 })..width as usize {
            result.push(' ');
        }
    }

    result
}

/// Creates a styled border block.
pub fn create_block(title: &str, focused: bool) -> Block {
    let style = if focused {
        Style::default().fg(Color::Cyan).add_modifier(Modifier::BOLD)
    } else {
        Style::default().fg(Color::DarkGray)
    };

    Block::default()
        .borders(Borders::ALL)
        .title(title)
        .border_style(style)
}

/// Creates a now-playing display string.
pub fn format_duration(secs: u64) -> String {
    let hours = secs / 3600;
    let minutes = (secs % 3600) / 60;
    let seconds = secs % 60;

    if hours > 0 {
        format!("{}:{:02}:{:02}", hours, minutes, seconds)
    } else {
        format!("{}:{:02}", minutes, seconds)
    }
}

/// Truncates text to fit in a width, adding ellipsis if needed.
#[allow(dead_code)]
pub fn truncate_text(text: &str, width: u16) -> String {
    if text.len() as u16 <= width {
        text.to_string()
    } else {
        let truncate_at = (width.saturating_sub(1)) as usize;
        format!("{}…", &text[..truncate_at.min(text.len())])
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_braille_bar_0_percent() {
        let bar = render_braille_bar(10, 0.0);
        assert_eq!(bar.chars().count(), 10);
        assert!(bar.contains(' '));
    }

    #[test]
    fn test_braille_bar_100_percent() {
        let bar = render_braille_bar(10, 1.0);
        assert_eq!(bar.chars().count(), 10);
        assert_eq!(bar.chars().all(|c| c == '█'), true);
    }

    #[test]
    fn test_braille_bar_50_percent() {
        let bar = render_braille_bar(10, 0.5);
        assert_eq!(bar.chars().count(), 10);
    }

    #[test]
    fn test_format_duration() {
        assert_eq!(format_duration(0), "0:00");
        assert_eq!(format_duration(60), "1:00");
        assert_eq!(format_duration(3661), "1:01:01");
    }

    #[test]
    fn test_truncate_text() {
        let text = "This is a very long text";
        let truncated = truncate_text(text, 10);
        assert_eq!(truncated.chars().count(), 10);
        assert!(truncated.ends_with('…'));
    }
}

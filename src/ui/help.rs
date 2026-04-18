//! Help overlay modal.

use ratatui::{
    prelude::*,
    widgets::{Block, Borders, Paragraph},
};

/// Renders the help overlay.
pub fn render_help_overlay(_area: Rect) -> Paragraph<'static> {
    let help_text = vec![
        Line::from(" RESONIX - KEYBOARD SHORTCUTS"),
        Line::from(""),
        Line::from("Navigation:"),
        Line::from("  j/k        - Up/Down"),
        Line::from("  h/l        - Pane focus"),
        Line::from("  g/G        - Top/Bottom"),
        Line::from("  Ctrl+d/u   - Page down/up"),
        Line::from(""),
        Line::from("Playback:"),
        Line::from("  Enter      - Play"),
        Line::from("  Space      - Pause/Resume"),
        Line::from("  n/p        - Next/Previous"),
        Line::from("  s          - Stop"),
        Line::from(""),
        Line::from("Volume & Seeking:"),
        Line::from("  [/]        - Volume down/up"),
        Line::from("  ,/.        - Seek -/+ 5s"),
        Line::from(""),
        Line::from("Queue & UI:"),
        Line::from("  a/d        - Add/Remove"),
        Line::from("  Tab        - Cycle panes"),
        Line::from("  /          - Search"),
        Line::from("  r          - Rescan library"),
        Line::from("  ?          - Help"),
        Line::from("  q          - Quit"),
        Line::from("  Ctrl+C     - Force quit"),
    ];

    Paragraph::new(help_text)
        .block(Block::default().borders(Borders::ALL).title("Help"))
        .style(Style::default().fg(Color::White))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_render_help_overlay() {
        let area = Rect::new(0, 0, 60, 30);
        let _para = render_help_overlay(area);
        // Just verify it doesn't panic
    }
}

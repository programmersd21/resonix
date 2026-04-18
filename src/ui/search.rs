//! Search overlay modal.

use crate::app::state::AppState;
use ratatui::{
    prelude::*,
    widgets::{Block, Borders, Paragraph},
};

/// Renders the search overlay.
pub fn render_search_overlay(state: &AppState, _area: Rect) -> Paragraph {
    let mut text = vec![Line::from("Search: ")];

    if state.search_active {
        let input_line = vec![
            Span::raw("Search: "),
            Span::styled(
                &state.search_query,
                Style::default()
                    .fg(Color::Cyan)
                    .add_modifier(Modifier::BOLD),
            ),
            Span::raw("_"),
        ];
        text = vec![Line::from(input_line)];

        if !state.search_results.is_empty() {
            text.push(Line::from(format!("Results: {}", state.search_results.len())));
        }
    }

    Paragraph::new(text)
        .block(Block::default().borders(Borders::ALL).title("Search"))
        .style(Style::default().fg(Color::White))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_render_search_overlay_inactive() {
        let state = AppState::new();
        let area = Rect::new(0, 0, 60, 5);
        let _para = render_search_overlay(&state, area);
        // Just verify it doesn't panic
    }

    #[test]
    fn test_render_search_overlay_active() {
        let mut state = AppState::new();
        state.search_active = true;
        state.search_query = "test".to_string();
        state.search_results = vec![1, 2, 3];

        let area = Rect::new(0, 0, 60, 5);
        let _para = render_search_overlay(&state, area);
        // Just verify it doesn't panic
    }
}

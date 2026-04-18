//! Artist/album browser pane.

use crate::app::state::AppState;
use ratatui::{
    prelude::*,
    widgets::{List, ListItem},
};
use super::widgets;

/// Renders the artist browser pane.
pub fn render_library_pane(state: &AppState, _area: Rect) -> List {
    let artists: Vec<ListItem> = state
        .artists
        .iter()
        .enumerate()
        .map(|(idx, artist)| {
            let is_selected = idx == state.selected_idx;
            let style = if is_selected {
                Style::default()
                    .fg(Color::Cyan)
                    .add_modifier(Modifier::BOLD)
            } else {
                Style::default()
            };

            ListItem::new(artist.clone()).style(style)
        })
        .collect();

    let block = widgets::create_block("Artists", state.focus_pane == crate::app::state::FocusPane::Artists);

    List::new(artists)
        .block(block)
        .style(Style::default().fg(Color::White))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_render_library_pane() {
        let mut state = AppState::new();
        state.artists = vec!["Artist 1".to_string(), "Artist 2".to_string()];
        state.selected_idx = 0;

        let area = Rect::new(0, 0, 20, 10);
        let _list = render_library_pane(&state, area);
        // Just verify it doesn't panic
    }
}

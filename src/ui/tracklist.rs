//! Track list pane.

use crate::app::state::AppState;
use ratatui::{
    prelude::*,
    widgets::{List, ListItem},
};
use super::widgets;

/// Renders the track list pane.
pub fn render_tracklist_pane(state: &AppState, _area: Rect) -> List {
    let tracks: Vec<ListItem> = state
        .all_tracks
        .iter()
        .enumerate()
        .map(|(idx, track)| {
            let is_selected = idx == state.selected_idx;
            let is_playing = Some(track.id) == state.current_track_id;

            let prefix = if is_playing { "♪ " } else { "  " };
            let display = format!("{}{} — {}", prefix, track.artist, track.title);

            let style = if is_selected {
                Style::default()
                    .fg(Color::Cyan)
                    .add_modifier(Modifier::BOLD)
            } else if is_playing {
                Style::default().fg(Color::Magenta)
            } else {
                Style::default()
            };

            ListItem::new(display).style(style)
        })
        .collect();

    let block = widgets::create_block(
        "Tracks",
        state.focus_pane == crate::app::state::FocusPane::Tracklist,
    );

    List::new(tracks)
        .block(block)
        .style(Style::default().fg(Color::White))
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::types::Track;
    use std::time::Duration;

    #[test]
    fn test_render_tracklist_pane() {
        let mut state = AppState::new();
        state.all_tracks = vec![
            Track::new(
                1,
                "a.mp3".into(),
                "Title 1".to_string(),
                "Artist 1".to_string(),
                "Album".to_string(),
                Duration::from_secs(180),
            ),
            Track::new(
                2,
                "b.mp3".into(),
                "Title 2".to_string(),
                "Artist 2".to_string(),
                "Album".to_string(),
                Duration::from_secs(200),
            ),
        ];
        state.selected_idx = 0;

        let area = Rect::new(0, 0, 60, 20);
        let _list = render_tracklist_pane(&state, area);
        // Just verify it doesn't panic
    }
}

//! Now-playing display bar.

use crate::app::state::AppState;
use ratatui::{
    prelude::*,
    widgets::{Block, Borders, Gauge},
};
use super::widgets;

/// Renders the now-playing bar.
pub fn render_nowplaying_bar(state: &AppState, _area: Rect) -> impl Widget {
    let duration_secs = state
        .all_tracks
        .iter()
        .find(|t| Some(t.id) == state.current_track_id)
        .map(|t| t.duration.as_secs())
        .unwrap_or(0);

    let progress = if duration_secs > 0 {
        (state.current_position.as_secs() as f64 / duration_secs as f64) * 100.0
    } else {
        0.0
    };

    let track_display = state
        .all_tracks
        .iter()
        .find(|t| Some(t.id) == state.current_track_id)
        .map(|t| {
            format!(
                "{} — {} ({})",
                t.artist,
                t.title,
                widgets::format_duration(t.duration.as_secs())
            )
        })
        .unwrap_or_else(|| "No track playing".to_string());

    let status = if state.is_playing { "▶" } else { "⏸" };
    let volume_display = format!("Vol: {:.0}%", state.volume * 100.0);

    let title = format!("{} {}", status, track_display);

    Gauge::default()
        .block(
            Block::default()
                .borders(Borders::TOP)
                .title_alignment(Alignment::Left)
                .title(title),
        )
        .gauge_style(Style::default().fg(Color::Cyan))
        .ratio(progress / 100.0)
        .label(format!(
            "{} / {} ({})",
            widgets::format_duration(state.current_position.as_secs()),
            widgets::format_duration(duration_secs),
            volume_display
        ))
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::types::Track;
    use std::time::Duration;

    #[test]
    fn test_render_nowplaying_bar() {
        let mut state = AppState::new();
        state.all_tracks = vec![Track::new(
            1,
            "test.mp3".into(),
            "Title".to_string(),
            "Artist".to_string(),
            "Album".to_string(),
            Duration::from_secs(180),
        )];
        state.current_track_id = Some(1);
        state.is_playing = true;

        let area = Rect::new(0, 0, 80, 3);
        let _widget = render_nowplaying_bar(&state, area);
        // Just verify it doesn't panic
    }
}

//! Terminal UI rendering.

pub mod help;
pub mod library;
pub mod nowplaying;
pub mod search;
pub mod tracklist;
pub mod widgets;

use crate::app::state::AppState;
use ratatui::{
    prelude::*,
    Terminal,
    widgets::Paragraph,
};
use std::io;

/// Renderer for the terminal UI.
pub struct UiRenderer;

impl UiRenderer {
    /// Renders the full UI for the current state.
    pub fn render(terminal: &mut Terminal<impl Backend>, state: &AppState) -> io::Result<()> {
        terminal.draw(|f| {
            let size = f.area();

            // Decide layout based on terminal size
            if size.width < 80 {
                // Compact mode - no left pane
                Self::render_compact(f, state, size);
            } else {
                // Full layout
                Self::render_full(f, state, size);
            }
        })?;

        Ok(())
    }

    /// Renders the full three-pane layout.
    fn render_full(f: &mut Frame, state: &AppState, size: Rect) {
        use ratatui::layout::{Constraint, Direction, Layout};

        let chunks = Layout::default()
            .direction(Direction::Vertical)
            .constraints([
                Constraint::Min(1),
                Constraint::Length(3),
            ])
            .split(size);

        let content_area = chunks[0];
        let nowplaying_area = chunks[1];

        // Split content into left (artists) and right (tracks)
        let content_chunks = Layout::default()
            .direction(Direction::Horizontal)
            .constraints([Constraint::Percentage(25), Constraint::Percentage(75)])
            .split(content_area);

        let library_list = library::render_library_pane(state, content_chunks[0]);
        f.render_widget(library_list, content_chunks[0]);

        let tracklist = tracklist::render_tracklist_pane(state, content_chunks[1]);
        f.render_widget(tracklist, content_chunks[1]);

        let nowplaying = nowplaying::render_nowplaying_bar(state, nowplaying_area);
        f.render_widget(nowplaying, nowplaying_area);

        // Render overlays
        if state.show_help {
            let help_widget = help::render_help_overlay(size);
            let inner_area = Rect::new(
                size.width / 10,
                size.height / 10,
                size.width * 8 / 10,
                size.height * 8 / 10,
            );
            f.render_widget(help_widget, inner_area);
        }

        if state.search_active {
            let search_area = Rect::new(5, 2, size.width.saturating_sub(10), 5);
            let search_widget = search::render_search_overlay(state, search_area);
            f.render_widget(search_widget, search_area);
        }

        if state.show_scanning {
            let modal_text = Paragraph::new("Scanning library...")
                .alignment(Alignment::Center)
                .style(Style::default().fg(Color::Cyan));
            let inner_area = Rect::new(
                size.width / 3,
                size.height / 2,
                size.width / 3,
                3,
            );
            f.render_widget(modal_text, inner_area);
        }
    }

    /// Renders compact layout for narrow terminals.
    fn render_compact(f: &mut Frame, state: &AppState, size: Rect) {
        use ratatui::layout::{Constraint, Direction, Layout};

        let chunks = Layout::default()
            .direction(Direction::Vertical)
            .constraints([
                Constraint::Min(1),
                Constraint::Length(3),
            ])
            .split(size);

        let tracklist = tracklist::render_tracklist_pane(state, chunks[0]);
        f.render_widget(tracklist, chunks[0]);

        let nowplaying = nowplaying::render_nowplaying_bar(state, chunks[1]);
        f.render_widget(nowplaying, chunks[1]);

        if state.show_help {
            let help_widget = help::render_help_overlay(size);
            let inner_area = Rect::new(
                size.width / 10,
                size.height / 10,
                size.width * 8 / 10,
                size.height * 8 / 10,
            );
            f.render_widget(help_widget, inner_area);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_ui_renderer_exists() {
        let _renderer = UiRenderer;
    }
}

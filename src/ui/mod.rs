//! Rendering. Reads the application state and draws it.

mod home;
mod lookup;
mod theme;

use ratatui::{
    Frame,
    widgets::{Block, Borders, Paragraph},
};

use crate::{
    app::{App, Screen},
    catalog::CATALOG,
};

/// `app` is mutable only so that the scroll position can be clamped.
pub fn render(frame: &mut Frame, app: &mut App) {
    match app.screen {
        Screen::Categories => home::render_categories(frame, app.selected),
        Screen::Tools { category } => home::render_tools(frame, category, app.selected),
        Screen::Tool { category, tool } => match CATALOG[category].tools[tool].kind {
            Some(kind) => {
                let state = app.lookups.entry(kind).or_default();
                lookup::render(frame, kind.spec(), &app.target, state);
            }
            None => {
                let placeholder = Paragraph::new("TOOL NOT IMPLEMENTED YET")
                    .block(Block::default().borders(Borders::ALL));
                frame.render_widget(placeholder, frame.area());
            }
        },
    }
}

pub mod banner;
pub mod categories;
pub mod theme;
pub mod tools;

use ratatui::{
    Frame,
    layout::{Constraint, Layout},
    widgets::{Block, Borders, ListState, Paragraph},
};

use crate::{app::App, tools as tool_data};

pub fn render(frame: &mut Frame, app: &App) {
    if app.current_tool.is_some() {
        if app.current_category == Some(0) && app.current_tool == Some(0) {
            crate::screens::dns_lookup::render(frame, app);
        } else if app.current_category == Some(0) && app.current_tool == Some(1) {
            crate::screens::whois_lookup::render(frame, app);
        } else {
            let placeholder = Paragraph::new("TOOL NOT IMPLEMENTED YET")
                .block(Block::default().borders(Borders::ALL));

            frame.render_widget(placeholder, frame.area());
        }

        return;
    }

    let layout = Layout::vertical([
        Constraint::Fill(1),
        Constraint::Length(10),
        Constraint::Length(3),
        Constraint::Length(1),
        Constraint::Fill(1),
    ])
    .split(frame.area());

    let columns = Layout::horizontal([Constraint::Percentage(50), Constraint::Percentage(50)])
        .split(layout[4]);

    frame.render_widget(banner::display_vulex(), layout[1]);
    frame.render_widget(banner::display_sbt(), layout[2]);
    frame.render_widget(Block::new().borders(Borders::BOTTOM), layout[3]);

    let mut left_state = ListState::default();
    let mut right_state = ListState::default();

    if app.selected < 4 {
        left_state.select(Some(app.selected));
    } else {
        right_state.select(Some(app.selected - 4));
    }

    if let Some(category) = app.current_category {
        let mut tool_state = ListState::default();
        tool_state.select(Some(app.selected));

        frame.render_stateful_widget(
            self::tools::display_tools(tool_data::get_tools(category)),
            layout[4],
            &mut tool_state,
        );
    } else {
        frame.render_stateful_widget(
            categories::display_categories(get_categories(), 0, 4),
            columns[0],
            &mut left_state,
        );

        frame.render_stateful_widget(
            categories::display_categories(get_categories(), 4, 8),
            columns[1],
            &mut right_state,
        );
    }
}

fn get_categories() -> Vec<&'static str> {
    vec![
        "RECONNAISSANCE",
        "NETWORK",
        "WEB SECURITY",
        "VULNERABILITY ANALYSIS",
        "OSINT",
        "ANALYSIS",
        "SYSTEM",
        "PROJECT MANAGEMENT",
    ]
}

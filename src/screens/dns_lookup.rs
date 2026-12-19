use crate::app::App;

use ratatui::{
    Frame,
    layout::{Alignment, Constraint, Direction, Layout},
    style::{Color, Style},
    widgets::{Block, Borders, Paragraph},
};

pub fn render(frame: &mut Frame, app: &App) {
    let layout = Layout::default()
        .direction(Direction::Vertical)
        .constraints([
            Constraint::Length(3),
            Constraint::Length(3),
            Constraint::Min(1),
        ])
        .split(frame.area());

    let title = Paragraph::new("DNS LOOKUP")
        .style(Style::default().fg(Color::LightBlue).bold())
        .alignment(Alignment::Center)
        .block(
            Block::default()
                .borders(Borders::ALL)
                .border_style(Style::default().fg(Color::LightBlue)),
        );

    let display_text = if app.domain.is_empty() {
        "enter a domain (e.g. google.com)"
    } else {
        app.domain.as_str()
    };

    let input = Paragraph::new(display_text).block(
        Block::default()
            .borders(Borders::ALL)
            .border_style(Style::default().fg(Color::LightBlue)),
    );

    frame.render_widget(title, layout[0]);
    frame.render_widget(input, layout[2]);
    frame.set_cursor_position((
        layout[2].x + 1 + app.cursor_position as u16,
        layout[2].y + 1,
    ));
}

use crate::app::App;
use crate::ui::theme;

use ratatui::{
    Frame,
    layout::{Alignment, Constraint, Direction, Layout},
    style::Style,
    widgets::{Block, Borders, Paragraph},
};

pub fn render(frame: &mut Frame, app: &App) {
    let layout = Layout::default()
        .direction(Direction::Vertical)
        .constraints([
            Constraint::Length(4),
            Constraint::Length(1),
            Constraint::Length(3),
            Constraint::Min(1),
            Constraint::Length(1),
        ])
        .split(frame.area());

    let title = Paragraph::new("DNS LOOKUP\nDomain name resolution")
        .style(Style::default().fg(theme::TEXT).bold())
        .alignment(Alignment::Center)
        .block(
            Block::default()
                .borders(Borders::ALL)
                .border_style(Style::default().fg(theme::PRIMARY)),
        );

    let display_text = if app.domain.is_empty() {
        "enter a domain (e.g. google.com)"
    } else {
        app.domain.as_str()
    };

    let is_valid = app.is_valid_domain();

    let input_label =
        Paragraph::new("TARGET DOMAIN").style(Style::default().fg(theme::MUTED).bold());

    let input =
        Paragraph::new(display_text).block(Block::default().borders(Borders::ALL).border_style(
            Style::default().fg(if app.domain.is_empty() {
                theme::PRIMARY
            } else if is_valid {
                theme::SUCCESS
            } else {
                theme::DANGER
            }),
        ));

    let loading_text = if app.is_loading {
        format!("SEARCHING{}", ".".repeat(app.loading_frame % 4))
    } else {
        "READY".to_string()
    };

    let loading_color = if app.is_loading {
        theme::PRIMARY
    } else {
        theme::SUCCESS
    };

    let loading_status = Paragraph::new(loading_text)
        .style(Style::default().fg(loading_color).bold())
        .alignment(Alignment::Right);

    let status_layout =
        Layout::horizontal([Constraint::Percentage(70), Constraint::Percentage(30)])
            .split(layout[4]);

    let status_text = if app.domain.is_empty() {
        "enter a valid domain to continue"
    } else if is_valid {
        "Domain looks valid"
    } else {
        "Invalid domain format"
    };

    let status_color = if app.domain.is_empty() {
        theme::PRIMARY
    } else if is_valid {
        theme::SUCCESS
    } else {
        theme::DANGER
    };

    let status = Paragraph::new(status_text).style(Style::default().fg(status_color));

    let results_panel = Block::default()
        .borders(Borders::ALL)
        .border_style(Style::default().fg(theme::PRIMARY))
        .title(" RESULTS ");

    let results_text = if app.is_loading {
        "Resolving domain...".to_string()
    } else if !app.dns_ipv4.is_empty() || !app.dns_ipv6.is_empty() {
        format!(
            "IPv4: {}\n\nIPv6: {}",
            app.dns_ipv4.join("\n"),
            app.dns_ipv6.join("\n")
        )
    } else if let Some(error) = &app.lookup_error {
        format!("DNS lookup failed:\n{}", error)
    } else {
        "DNS records will appear here".to_string()
    };

    let results_color = if app.lookup_error.is_some() {
        theme::DANGER
    } else if !app.dns_ipv4.is_empty() || !app.dns_ipv6.is_empty() {
        theme::SUCCESS
    } else {
        theme::MUTED
    };

    let results = Paragraph::new(results_text)
        .style(Style::default().fg(results_color))
        .block(results_panel);

    frame.render_widget(title, layout[0]);
    frame.render_widget(input_label, layout[1]);
    frame.render_widget(input, layout[2]);
    frame.set_cursor_position((
        layout[2].x + 1 + app.cursor_position as u16,
        layout[2].y + 1,
    ));
    frame.render_widget(results, layout[3]);
    frame.render_widget(loading_status, status_layout[1]);
    frame.render_widget(status, status_layout[0]);
}

//! Home screen: banner above the category or tool menu.

use ratatui::{
    Frame,
    layout::{Alignment, Constraint, Layout, Rect},
    style::Style,
    text::{Line, Span},
    widgets::{Block, Borders, List, ListItem, ListState, Paragraph},
};

use super::theme;
use crate::catalog::CATALOG;

const BANNER: &str = r#"
        ██▒   █▓ █    ██  ██▓    ▓█████ ▒██   ██▒
       ▓██░   █▒ ██  ▓██▒▓██▒    ▓█   ▀ ▒▒ █ █ ▒░
        ▓██  █▒░▓██  ▒██░▒██░    ▒███   ░░  █   ░
         ▒██ █░░▓▓█  ░██░▒██░    ▒▓█  ▄  ░ █ █ ▒
          ▒▀█░  ▒▒█████▓ ░██████▒░▒████▒▒██▒ ▒██▒
          ░ ▐░  ░▒▓▒ ▒ ▒ ░ ▒░▓  ░░░ ▒░ ░▒▒ ░ ░▓ ░
          ░ ░░  ░░▒░ ░ ░ ░ ░ ▒  ░ ░ ░  ░░░   ░▒ ░
            ░░   ░░░ ░ ░   ░ ░      ░    ░    ░
             ░     ░         ░  ░   ░  ░ ░    ░
             "#;

pub fn render_categories(frame: &mut Frame, selected: usize) {
    let area = render_banner(frame);
    let columns =
        Layout::horizontal([Constraint::Percentage(50), Constraint::Percentage(50)]).split(area);
    let per_column = CATALOG.len() / 2;

    for (column, categories) in CATALOG.chunks(per_column).enumerate() {
        let first = column * per_column;
        let names = categories.iter().map(|category| category.name);
        // `None` when the selection is in the other column.
        let row = selected.checked_sub(first).filter(|row| *row < per_column);

        let mut state = ListState::default().with_selected(row);
        frame.render_stateful_widget(menu(names, first), columns[column], &mut state);
    }
}

pub fn render_tools(frame: &mut Frame, category: usize, selected: usize) {
    let area = render_banner(frame);
    let names = CATALOG[category].tools.iter().map(|tool| tool.name);

    let mut state = ListState::default().with_selected(Some(selected));
    frame.render_stateful_widget(menu(names, 0), area, &mut state);
}

/// Draws the header and returns the area left for the menu.
fn render_banner(frame: &mut Frame) -> Rect {
    let layout = Layout::vertical([
        Constraint::Fill(1),
        Constraint::Length(10),
        Constraint::Length(3),
        Constraint::Length(1),
        Constraint::Fill(1),
    ])
    .split(frame.area());

    let banner = Paragraph::new(BANNER)
        .alignment(Alignment::Center)
        .style(Style::default().fg(theme::ACCENT));
    let subtitle = Paragraph::new("\n\n         ADVANCED SECURITY TOOLKIT.")
        .alignment(Alignment::Center)
        .style(Style::default().fg(theme::ALERT));

    frame.render_widget(banner, layout[1]);
    frame.render_widget(subtitle, layout[2]);
    frame.render_widget(Block::new().borders(Borders::BOTTOM), layout[3]);
    layout[4]
}

/// Numbered list; `first` is the number of items shown before this one.
fn menu(names: impl Iterator<Item = &'static str>, first: usize) -> List<'static> {
    let items = names.enumerate().map(|(index, name)| {
        let number = format!("[{:02}]", first + index + 1);
        ListItem::new(Line::from(vec![
            Span::styled(number, Style::default().fg(theme::ACCENT).bold()),
            Span::raw(" "),
            Span::styled(name, Style::default().fg(theme::WHITE).bold()),
        ]))
    });

    List::new(items)
        .highlight_style(
            Style::default()
                .bg(theme::HIGHLIGHT)
                .fg(theme::WHITE)
                .bold(),
        )
        .block(
            Block::default()
                .borders(Borders::ALL)
                .border_style(Style::default().fg(theme::ACCENT)),
        )
}

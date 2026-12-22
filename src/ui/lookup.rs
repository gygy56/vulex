//! Screen shared by every "target in, report out" tool.

use ratatui::{
    Frame,
    layout::{Alignment, Constraint, Layout, Rect},
    style::{Color, Style, Stylize},
    text::Line,
    widgets::{Block, Borders, Paragraph, Wrap},
};

use super::theme;
use crate::{
    app::{Lookup, LookupState, TextInput},
    tools::LookupSpec,
    validation::DomainName,
};

/// Duration of one step of the loading dots, in milliseconds.
const DOT_STEP: u128 = 350;

pub fn render(frame: &mut Frame, spec: &LookupSpec, input: &TextInput, lookup: &mut Lookup) {
    let [title, label, field, results, footer] = Layout::vertical([
        Constraint::Length(4),
        Constraint::Length(1),
        Constraint::Length(3),
        Constraint::Min(1),
        Constraint::Length(1),
    ])
    .areas(frame.area());

    render_title(frame, title, spec);
    frame.render_widget(
        Paragraph::new("TARGET DOMAIN").style(Style::default().fg(theme::MUTED).bold()),
        label,
    );

    let (hint, color) = validity(input.value());
    render_input(frame, field, input, color);
    render_results(frame, results, spec, lookup);
    render_footer(frame, footer, spec, &lookup.state, hint, color);
}

fn validity(value: &str) -> (&'static str, Color) {
    if value.is_empty() {
        ("enter a valid domain to continue", theme::PRIMARY)
    } else if DomainName::parse(value).is_some() {
        ("Domain looks valid", theme::SUCCESS)
    } else {
        ("Invalid domain format", theme::DANGER)
    }
}

fn bordered(color: Color) -> Block<'static> {
    Block::default()
        .borders(Borders::ALL)
        .border_style(Style::default().fg(color))
}

fn render_title(frame: &mut Frame, area: Rect, spec: &LookupSpec) {
    let title = Paragraph::new(format!("{}\n{}", spec.title, spec.subtitle))
        .style(Style::default().fg(theme::TEXT).bold())
        .alignment(Alignment::Center)
        .block(bordered(theme::PRIMARY));
    frame.render_widget(title, area);
}

fn render_input(frame: &mut Frame, area: Rect, input: &TextInput, color: Color) {
    let text = match input.value() {
        "" => "enter a domain (e.g. google.com)",
        value => value,
    };
    // Scroll long input horizontally so the cursor stays inside the box.
    let cursor = Line::from(input.text_before_cursor()).width();
    let visible = usize::from(area.width.saturating_sub(3));
    let offset = cursor.saturating_sub(visible);

    frame.render_widget(
        Paragraph::new(text)
            .scroll((0, to_u16(offset)))
            .block(bordered(color)),
        area,
    );
    frame.set_cursor_position((area.x + 1 + to_u16(cursor - offset), area.y + 1));
}

fn render_results(frame: &mut Frame, area: Rect, spec: &LookupSpec, lookup: &mut Lookup) {
    let mut block = bordered(theme::PRIMARY);
    let height = usize::from(block.inner(area).height);
    // The title says which domain the content belongs to: the input may have changed.
    let title = match &lookup.state {
        LookupState::Idle => format!(" {} ", spec.panel_title),
        LookupState::Loading { target, .. } | LookupState::Done { target, .. } => {
            format!(" {} - {target} ", spec.panel_title)
        }
    };
    block = block.title(title);

    let paragraph = match &lookup.state {
        LookupState::Idle => Paragraph::new(spec.idle_message).fg(theme::MUTED),
        LookupState::Loading { .. } => Paragraph::new(spec.loading_message).fg(theme::MUTED),
        LookupState::Done {
            result: Err(error), ..
        } => Paragraph::new(format!("{}:\n{error}", spec.error_title))
            .fg(theme::DANGER)
            .wrap(Wrap { trim: false }),
        LookupState::Done {
            result: Ok(report), ..
        } => {
            let lines = report.lines();
            let overflow = lines.len().saturating_sub(height);
            lookup.scroll = lookup.scroll.min(overflow);
            if overflow > 0 {
                block = block.title_bottom(" Up/Down to scroll ");
            }
            Paragraph::new(lines.into_iter().map(Line::from).collect::<Vec<_>>())
                .fg(theme::SUCCESS)
                .scroll((to_u16(lookup.scroll), 0))
        }
    };

    frame.render_widget(paragraph.block(block), area);
}

fn render_footer(
    frame: &mut Frame,
    area: Rect,
    spec: &LookupSpec,
    state: &LookupState,
    hint: &str,
    hint_color: Color,
) {
    let [left, right] =
        Layout::horizontal([Constraint::Percentage(70), Constraint::Percentage(30)]).areas(area);

    let (status, color) = match state {
        LookupState::Loading { since, .. } => {
            let dots = (since.elapsed().as_millis() / DOT_STEP % 4) as usize;
            (
                format!("{}{}", spec.loading_label, ".".repeat(dots)),
                theme::PRIMARY,
            )
        }
        _ => ("READY".to_string(), theme::SUCCESS),
    };

    frame.render_widget(Paragraph::new(hint).fg(hint_color), left);
    frame.render_widget(
        Paragraph::new(status)
            .style(Style::default().fg(color).bold())
            .alignment(Alignment::Right),
        right,
    );
}

fn to_u16(value: usize) -> u16 {
    u16::try_from(value).unwrap_or(u16::MAX)
}

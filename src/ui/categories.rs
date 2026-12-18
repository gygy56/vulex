use ratatui::{
    style::{Color, Style},
    text::{Line, Span},
    widgets::{Block, Borders, List, ListItem},
};

pub fn display_categories(
    categories: Vec<&'static str>,
    start: usize,
    end: usize,
) -> List<'static> {
    let items: Vec<ListItem> = categories
        .iter()
        .enumerate()
        .skip(start)
        .take(end - start)
        .map(|(i, category)| {
            let number = format!("[{:02}]", i + 1);

            ListItem::new(Line::from(vec![
                Span::styled(number, Style::default().fg(Color::LightBlue).bold()),
                Span::raw(" "),
                Span::styled(*category, Style::default().fg(Color::White).bold()),
            ]))
        })
        .collect();

    List::new(items)
        .highlight_style(Style::default().bg(Color::Blue).fg(Color::White).bold())
        .block(
            Block::default()
                .borders(Borders::ALL)
                .border_style(Style::default().fg(Color::LightBlue)),
        )
}

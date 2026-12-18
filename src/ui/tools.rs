use ratatui::{
    style::{Color, Style},
    text::{Line, Span},
    widgets::{Block, Borders, List, ListItem},
};

pub fn display_tools(tools: Vec<&'static str>) -> List<'static> {
    let items: Vec<ListItem> = tools
        .iter()
        .enumerate()
        .map(|(i, tool)| {
            let number = format!("[{:02}]", i + 1);

            ListItem::new(Line::from(vec![
                Span::styled(number, Style::default().fg(Color::LightBlue).bold()),
                Span::raw(" "),
                Span::styled(*tool, Style::default().fg(Color::White).bold()),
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

use ratatui::{
    DefaultTerminal, Frame,
    crossterm::event::{Event, KeyCode},
    layout::{Alignment, Constraint, Layout},
    style::{Color, Style},
    text::{Line, Span},
    widgets::{Block, Borders, List, ListItem, ListState, Paragraph},
};

mod tools;
mod ui;

struct App {
    selected: usize,
    current_category: Option<usize>,
}

fn main() -> color_eyre::Result<()> {
    color_eyre::install()?;
    ratatui::run(app)?;
    Ok(())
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

fn app(terminal: &mut DefaultTerminal) -> std::io::Result<()> {
    let mut app = App {
        selected: 0,
        current_category: None,
    };

    loop {
        terminal.draw(|frame| render(frame, &app))?;

        if let Event::Key(key) = ratatui::crossterm::event::read()? {
            match key.code {
                KeyCode::Up => {
                    app.selected = app.selected.saturating_sub(1);
                }
                KeyCode::Down => {
                    let max = if app.current_category.is_some() { 9 } else { 7 };

                    app.selected = (app.selected + 1).min(max);
                }
                KeyCode::Left => {
                    app.selected = app.selected.saturating_sub(4);
                }
                KeyCode::Right => {
                    if app.current_category.is_none() {
                        app.selected = (app.selected + 4).min(7);
                    }
                }
                KeyCode::Char('q') => break Ok(()),
                KeyCode::Esc => {
                    if app.current_category.is_some() {
                        app.current_category = None;
                        app.selected = 0;
                    } else {
                        break Ok(());
                    }
                }
                KeyCode::Enter => {
                    if app.current_category.is_none() {
                        app.current_category = Some(app.selected);
                        app.selected = 0;
                    }
                }
                _ => {}
            }
        }
    }
}

fn render(frame: &mut Frame, app: &App) {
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

    frame.render_widget(ui::banner::display_vulex(), layout[1]);
    frame.render_widget(ui::banner::display_sbt(), layout[2]);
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
            ui::tools::display_tools(tools::get_tools(category)),
            layout[4],
            &mut tool_state,
        );
    } else {
        frame.render_stateful_widget(
            ui::categories::display_categories(get_categories(), 0, 4),
            columns[0],
            &mut left_state,
        );

        frame.render_stateful_widget(
            ui::categories::display_categories(get_categories(), 4, 8),
            columns[1],
            &mut right_state,
        );
    }
}

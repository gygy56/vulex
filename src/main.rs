use ratatui::{DefaultTerminal, crossterm::event::Event};

mod app;
mod screens;
mod tools;
mod ui;

fn main() -> color_eyre::Result<()> {
    color_eyre::install()?;
    ratatui::run(app)?;
    Ok(())
}

fn app(terminal: &mut DefaultTerminal) -> std::io::Result<()> {
    let mut app = app::App::new();

    loop {
        terminal.draw(|frame| ui::render(frame, &app))?;

        if let Event::Key(key) = ratatui::crossterm::event::read()? {
            if !app.handle_key(key.code) {
                break Ok(());
            }
        }
    }
}

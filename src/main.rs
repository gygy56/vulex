mod app;
mod catalog;
mod error;
mod net;
mod report;
mod tasks;
mod tools;
mod ui;
mod validation;

use std::time::Duration;

use ratatui::{
    DefaultTerminal,
    crossterm::event::{self, Event, KeyEventKind},
};

use crate::{
    app::{Action, App},
    tasks::TaskRunner,
};

/// Also the refresh period of the loading animation.
const TICK: Duration = Duration::from_millis(100);

fn main() -> color_eyre::Result<()> {
    color_eyre::install()?;
    ratatui::run(run)?;
    Ok(())
}

/// Event loop: draw, collect finished tasks, then handle the keyboard.
fn run(terminal: &mut DefaultTerminal) -> std::io::Result<()> {
    let mut app = App::new();
    let mut tasks = TaskRunner::new()?;

    loop {
        terminal.draw(|frame| ui::render(frame, &mut app))?;

        while let Some(outcome) = tasks.try_recv() {
            app.apply(outcome);
        }

        // Windows also reports key releases, which would type every character twice.
        if event::poll(TICK)?
            && let Event::Key(key) = event::read()?
            && key.kind != KeyEventKind::Release
        {
            match app.handle_key(key.code) {
                Action::Quit => return Ok(()),
                Action::Run(job) => tasks.spawn(job),
                Action::Continue => {}
            }
        }
    }
}

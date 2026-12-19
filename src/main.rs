use ratatui::{
    DefaultTerminal,
    crossterm::event::{self, Event},
};
use std::sync::mpsc;
use std::time::{Duration, Instant};

mod app;
mod dns;
mod rdap;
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
    let mut last_animation = Instant::now();

    let runtime = tokio::runtime::Runtime::new().map_err(std::io::Error::other)?;

    let (tx, rx) = mpsc::channel();

    loop {
        terminal.draw(|frame| ui::render(frame, &app))?;

        // Launch DNS lookup
        if app.lookup_requested {
            app.lookup_requested = false;

            let domain = app.domain.clone();
            let tx = tx.clone();

            runtime.spawn(async move {
                let ipv4 = dns::resolver::lookup_a(&domain).await;
                let ipv6 = dns::resolver::lookup_aaaa(&domain).await;
                let _ = tx.send((ipv4, ipv6));
            });
        }

        // Receive DNS results
        if let Ok((ipv4, ipv6)) = rx.try_recv() {
            app.is_loading = false;

            match ipv4 {
                Ok(addresses) => {
                    app.dns_ipv4 = addresses;
                }
                Err(error) => {
                    app.dns_ipv4.clear();
                    app.dns_error = Some(format!("IPv4: {}", error));
                }
            }

            match ipv6 {
                Ok(addresses) => {
                    app.dns_ipv6 = addresses;
                }
                Err(error) => {
                    app.dns_ipv6.clear();

                    if app.dns_error.is_none() {
                        app.dns_error = Some(format!("IPv6: {}", error));
                    }
                }
            }
        }

        // Handle keyboard
        if event::poll(Duration::from_millis(100))?
            && let Event::Key(key) = event::read()?
            && !app.handle_key(key.code)
        {
            break;
        }

        // Loading animation
        if app.is_loading && last_animation.elapsed() >= Duration::from_millis(350) {
            app.loading_frame = (app.loading_frame + 1) % 4;
            last_animation = Instant::now();
        }
    }

    Ok(())
}

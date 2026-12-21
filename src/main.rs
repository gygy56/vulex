use crate::{app::LookupRequest, rdap::client::WhoisData};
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

enum LookupResult {
    Dns(Result<Vec<String>, String>, Result<Vec<String>, String>),
    Whois(Result<WhoisData, String>),
}

fn main() -> color_eyre::Result<()> {
    color_eyre::install()?;
    ratatui::run(app)?;
    Ok(())
}

fn app(terminal: &mut DefaultTerminal) -> std::io::Result<()> {
    let mut app = app::App::new();
    let mut last_animation = Instant::now();

    let runtime = tokio::runtime::Runtime::new().map_err(std::io::Error::other)?;

    let (tx, rx) = mpsc::channel::<LookupResult>();

    loop {
        terminal.draw(|frame| ui::render(frame, &app))?;

        // Launch DNS lookup
        if let Some(request) = app.lookup_request.take() {
            let tx = tx.clone();

            match request {
                LookupRequest::Dns(domain) => {
                    runtime.spawn(async move {
                        // DNS
                        let ipv4 = dns::resolver::lookup_a(&domain).await;
                        let ipv6 = dns::resolver::lookup_aaaa(&domain).await;
                        let _ = tx.send(LookupResult::Dns(ipv4, ipv6));
                    });
                }
                LookupRequest::Whois(domain) => {
                    runtime.spawn(async move {
                        let data = rdap::client::lookup_domain(&domain)
                            .await
                            .map_err(|error| error.to_string());
                        let _ = tx.send(LookupResult::Whois(data));
                    });
                }
            }
        }

        // Receive lookup results
        if let Ok(result) = rx.try_recv() {
            app.is_loading = false;

            match result {
                LookupResult::Dns(ipv4, ipv6) => {
                    match ipv4 {
                        Ok(addresses) => {
                            app.dns_ipv4 = addresses;
                        }
                        Err(error) => {
                            app.dns_ipv4.clear();
                            app.lookup_error = Some(format!("IPv4: {}", error));
                        }
                    }

                    match ipv6 {
                        Ok(addresses) => {
                            app.dns_ipv6 = addresses;
                        }
                        Err(error) => {
                            app.dns_ipv6.clear();

                            if app.lookup_error.is_none() {
                                app.lookup_error = Some(format!("IPv6: {}", error));
                            }
                        }
                    }
                }

                LookupResult::Whois(data) => match data {
                    Ok(data) => app.whois_data = Some(data),
                    Err(error) => app.lookup_error = Some(error),
                },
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

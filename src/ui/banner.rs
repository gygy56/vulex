use ratatui::{
    layout::Alignment,
    style::{Color, Style},
    widgets::Paragraph,
};

pub fn display_vulex() -> Paragraph<'static> {
    let banner = r#"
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

    Paragraph::new(banner)
        .alignment(Alignment::Center)
        .style(Style::default().fg(Color::LightBlue))
}

pub fn display_sbt() -> Paragraph<'static> {
    Paragraph::new("\n\n         ADVANCED SECURITY TOOLKIT.")
        .alignment(Alignment::Center)
        .style(Style::default().fg(Color::Red))
}

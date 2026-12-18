use ratatui::{
    DefaultTerminal, Frame,
    crossterm::event::{Event, KeyCode},
    layout::{Alignment, Constraint, Layout},
    style::{Color, Style},
    text::{Line, Span},
    widgets::{Block, Borders, List, ListItem, ListState, Paragraph},
};

struct App {
    selected: usize,
    current_category: Option<usize>,
}

fn main() -> color_eyre::Result<()> {
    color_eyre::install()?;
    ratatui::run(app)?;
    Ok(())
}

fn display_vulex() -> Paragraph<'static> {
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

fn display_sbt() -> Paragraph<'static> {
    Paragraph::new("\n\n         ADVANCED SECURITY TOOLKIT.")
        .alignment(Alignment::Center)
        .style(Style::default().fg(Color::Red))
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

fn get_tools(category: usize) -> Vec<&'static str> {
    match category {
        // RECO
        0 => vec![
            "DNS LOOKUP",
            "WHOIS LOOKUP",
            "Subdomain Discovery",
            "IP Geolocation",
            "ASN Lookup",
            "Reverse DNS Lookup",
            "Certificate Lookup",
            "HTTP Headers Inspector",
            "Technology Detector",
            "Website Metadata Extractor",
        ],

        // NET
        1 => vec![
            "NETWORK DISCOVERY",
            "TCP Port Scanner",
            "Service Identifier",
            "Network Interface Inspector",
            "Local IP Inspector",
            "Public IP Inspector",
            "Traceroute",
            "Ping Monitor",
            "ARP Table Inspector",
            "Network Traffic Analyzer",
        ],

        // WEBSEC
        2 => vec![
            "HTTP Request Inspector",
            "HTTP Response Inspector",
            "Cookie Analyzer",
            "Security Headers Checker",
            "SSL/TLS Analyzer",
            "CSP Analyzer",
            "CORS Configuration Checker",
            "Robots.txt Inspector",
            "Sitemap Analyzer",
            "URL Structure Analyzer",
        ],

        // VUL ANALYSIS
        3 => vec![
            "CVE Search",
            "CVSS Calculator",
            "Vulnerability Database",
            "Software Version Checker",
            "Dependency Analyzer",
            "Configuration Auditor",
            "Outdated Software Detector",
            "Security Advisory Search",
            "Risk Assessment",
            "Vulnerability Report Generator",
        ],

        // OSINT
        4 => vec![
            "Username Search",
            "Domain Intelligence",
            "Email Domain Inspector",
            "Public DNS History",
            "Public Certificate History",
            "Metadata Extractor",
            "Public Repository Search",
            "Website Archive Lookup",
            "Public IP Intelligence",
            "Public Exposure Monitor",
        ],

        // ANALYSIS
        5 => vec![
            "Hash Calculator",
            "File Metadata Inspector",
            "File Signature Detector",
            "String Extractor",
            "Log Analyzer",
            "JSON Inspector",
            "Base64 Encoder/Decoder",
            "URL Encoder/Decoder",
            "Hexadecimal Converter",
            "Entropy Analyzer",
        ],

        // SYS
        6 => vec![
            "Process Inspector",
            "System Information",
            "Environment Inspector",
            "Disk Information",
            "Memory Monitor",
            "Service Inspector",
            "Firewall Status Checker",
            "Permission Auditor",
            "File Integrity Checker",
            "System Log Viewer",
        ],

        7 => vec![
            "Project Manager",
            "Target Manager",
            "Scope Manager",
            "Notes Manager",
            "Evidence Manager",
            "Scan History",
            "Task Manager",
            "Report Builder",
            "PDF Exporter",
            "HTML Exporter",
        ],
        _ => vec![],
    }
}

fn display_categories(start: usize, end: usize) -> List<'static> {
    let categories = get_categories();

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

fn display_tools(category: usize) -> List<'static> {
    let tools = get_tools(category);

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

    frame.render_widget(display_vulex(), layout[1]);
    frame.render_widget(display_sbt(), layout[2]);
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

        frame.render_stateful_widget(display_tools(category), layout[4], &mut tool_state);
    } else {
        frame.render_stateful_widget(display_categories(0, 4), columns[0], &mut left_state);

        frame.render_stateful_widget(display_categories(4, 8), columns[1], &mut right_state);
    }
}

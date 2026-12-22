use ratatui::crossterm::event::KeyCode;

use super::*;
use crate::error::ToolError;

fn press(app: &mut App, keys: &[KeyCode]) -> Action {
    let mut action = Action::Continue;
    for &key in keys {
        action = app.handle_key(key);
    }
    action
}

fn type_text(app: &mut App, text: &str) {
    for c in text.chars() {
        app.handle_key(KeyCode::Char(c));
    }
}

#[test]
fn navigates_the_menus() {
    let mut app = App::new();

    press(&mut app, &[KeyCode::Right, KeyCode::Down, KeyCode::Enter]);
    assert_eq!(app.screen, Screen::Tools { category: 5 });

    press(&mut app, &[KeyCode::Down, KeyCode::Enter]);
    assert_eq!(
        app.screen,
        Screen::Tool {
            category: 5,
            tool: 1
        }
    );

    press(&mut app, &[KeyCode::Esc, KeyCode::Esc]);
    assert_eq!(app.screen, Screen::Categories);
    assert_eq!(press(&mut app, &[KeyCode::Esc]), Action::Quit);
}

#[test]
fn launches_a_lookup_only_for_a_valid_domain() {
    let mut app = App::new();
    press(&mut app, &[KeyCode::Enter, KeyCode::Enter]);

    type_text(&mut app, "q.");
    assert_eq!(press(&mut app, &[KeyCode::Enter]), Action::Continue);

    type_text(&mut app, "com");
    let Action::Run(job) = press(&mut app, &[KeyCode::Enter]) else {
        panic!("expected a job");
    };
    assert_eq!(job.tool, ToolKind::DnsLookup);
    assert_eq!(job.target.as_str(), "q.com");
}

#[test]
fn keeps_results_and_errors_per_tool() {
    let mut app = App::new();
    press(&mut app, &[KeyCode::Enter, KeyCode::Down, KeyCode::Enter]);
    type_text(&mut app, "example.com");

    let Action::Run(job) = press(&mut app, &[KeyCode::Enter]) else {
        panic!("expected a job");
    };
    app.apply(Outcome {
        tool: job.tool,
        id: job.id,
        result: Err(ToolError::Timeout),
    });

    assert!(matches!(
        app.lookups[&ToolKind::WhoisLookup].state,
        LookupState::Done { result: Err(_), .. }
    ));
    assert!(!app.lookups.contains_key(&ToolKind::DnsLookup));
}

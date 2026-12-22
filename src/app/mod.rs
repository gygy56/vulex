//! Application state and keyboard navigation

mod input;
mod lookup;
#[cfg(test)]
mod tests;

use std::collections::HashMap;

use ratatui::crossterm::event::KeyCode;

pub use input::TextInput;
pub use lookup::{Lookup, LookupState};

use crate::{
    catalog::CATALOG,
    tasks::{Job, Outcome},
    tools::ToolKind,
    validation::DomainName,
};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Screen {
    Categories,
    Tools { category: usize },
    Tool { category: usize, tool: usize },
}

/// What the event loop must do after a key press.
#[derive(Debug, PartialEq, Eq)]
pub enum Action {
    Continue,
    Quit,
    Run(Job),
}

pub struct App {
    pub screen: Screen,
    /// Highlighted row of the current menu.
    pub selected: usize,
    /// Target field, shared so the domain follows you from tool to tool.
    pub target: TextInput,
    pub lookups: HashMap<ToolKind, Lookup>,
}

impl App {
    pub fn new() -> Self {
        Self {
            screen: Screen::Categories,
            selected: 0,
            target: TextInput::default(),
            lookups: HashMap::new(),
        }
    }

    pub fn handle_key(&mut self, key: KeyCode) -> Action {
        match self.screen {
            Screen::Categories => return self.categories_key(key),
            Screen::Tools { category } => return self.tools_key(category, key),
            Screen::Tool { category, tool } => match CATALOG[category].tools[tool].kind {
                Some(kind) if key != KeyCode::Esc => return self.lookup_key(kind, key),
                _ => match key {
                    KeyCode::Esc => self.screen = Screen::Tools { category },
                    KeyCode::Char('q') => return Action::Quit,
                    _ => {}
                },
            },
        }
        Action::Continue
    }

    pub fn apply(&mut self, outcome: Outcome) {
        if let Some(lookup) = self.lookups.get_mut(&outcome.tool) {
            lookup.finish(outcome.id, outcome.result);
        }
    }

    /// Two columns of four categories.
    fn categories_key(&mut self, key: KeyCode) -> Action {
        let last = CATALOG.len() - 1;
        let column = CATALOG.len() / 2;

        match key {
            KeyCode::Up => self.selected = self.selected.saturating_sub(1),
            KeyCode::Down => self.selected = (self.selected + 1).min(last),
            KeyCode::Left => self.selected = self.selected.saturating_sub(column),
            KeyCode::Right => self.selected = (self.selected + column).min(last),
            KeyCode::Enter => {
                self.screen = Screen::Tools {
                    category: self.selected,
                };
                self.selected = 0;
            }
            KeyCode::Char('q') | KeyCode::Esc => return Action::Quit,
            _ => {}
        }
        Action::Continue
    }

    fn tools_key(&mut self, category: usize, key: KeyCode) -> Action {
        let last = CATALOG[category].tools.len() - 1;

        match key {
            KeyCode::Up => self.selected = self.selected.saturating_sub(1),
            KeyCode::Down => self.selected = (self.selected + 1).min(last),
            KeyCode::Enter => {
                self.screen = Screen::Tool {
                    category,
                    tool: self.selected,
                };
            }
            KeyCode::Esc => {
                self.screen = Screen::Categories;
                self.selected = 0;
            }
            KeyCode::Char('q') => return Action::Quit,
            _ => {}
        }
        Action::Continue
    }

    fn lookup_key(&mut self, tool: ToolKind, key: KeyCode) -> Action {
        let lookup = self.lookups.entry(tool).or_default();

        match key {
            KeyCode::Enter => {
                if let Some(target) = DomainName::parse(self.target.value()) {
                    let id = lookup.start(target.as_str());
                    return Action::Run(Job { tool, id, target });
                }
            }
            // The upper bound depends on the panel height: the UI clamps it.
            KeyCode::Up => lookup.scroll = lookup.scroll.saturating_sub(1),
            KeyCode::Down => lookup.scroll = lookup.scroll.saturating_add(1),
            _ => self.target.handle_key(key),
        }
        Action::Continue
    }
}

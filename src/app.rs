use ratatui::crossterm::event::KeyCode;

pub struct App {
    pub selected: usize,
    pub current_category: Option<usize>,
}

impl App {
    pub fn new() -> Self {
        Self {
            selected: 0,
            current_category: None,
        }
    }

    pub fn handle_key(&mut self, key: KeyCode) -> bool {
        match key {
            KeyCode::Up => {
                self.selected = self.selected.saturating_sub(1);
            }
            KeyCode::Down => {
                let max = if self.current_category.is_some() {
                    9
                } else {
                    7
                };
                self.selected = (self.selected + 1).min(max);
            }
            KeyCode::Left => {
                if self.current_category.is_none() {
                    self.selected = self.selected.saturating_sub(4);
                }
            }
            KeyCode::Right => {
                if self.current_category.is_none() {
                    self.selected = (self.selected + 4).min(7);
                }
            }
            KeyCode::Char('q') => return false,
            KeyCode::Esc => {
                if self.current_category.is_some() {
                    self.current_category = None;
                    self.selected = 0;
                } else {
                    return false;
                }
            }
            KeyCode::Enter => {
                if self.current_category.is_none() {
                    self.current_category = Some(self.selected);
                    self.selected = 0;
                }
            }
            _ => {}
        }

        true
    }
}

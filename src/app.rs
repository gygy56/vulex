use ratatui::crossterm::event::KeyCode;

pub struct App {
    pub selected: usize,
    pub current_category: Option<usize>,
    pub current_tool: Option<usize>,
    pub domain: String,
    pub cursor_position: usize,
}

impl App {
    pub fn new() -> Self {
        Self {
            selected: 0,
            current_category: None,
            current_tool: None,
            domain: String::new(),
            cursor_position: 0,
        }
    }

    pub fn handle_key(&mut self, key: KeyCode) -> bool {
        if self.current_category == Some(0) && self.current_tool == Some(0) {
            match key {
                KeyCode::Char(c) => {
                    let mut chars: Vec<char> = self.domain.chars().collect();
                    chars.insert(self.cursor_position, c);
                    self.domain = chars.into_iter().collect();
                    self.cursor_position += 1;
                    return true;
                }
                KeyCode::Backspace => {
                    if self.cursor_position > 0 {
                        let mut chars: Vec<char> = self.domain.chars().collect();
                        chars.remove(self.cursor_position - 1);
                        self.domain = chars.into_iter().collect();
                        self.cursor_position -= 1;
                    }
                    return true;
                }
                KeyCode::Delete => {
                    let mut chars: Vec<char> = self.domain.chars().collect();

                    if self.cursor_position < chars.len() {
                        chars.remove(self.cursor_position);
                        self.domain = chars.into_iter().collect();
                    }
                    return true;
                }
                KeyCode::Left => {
                    self.cursor_position = self.cursor_position.saturating_sub(1);
                    return true;
                }
                KeyCode::Right => {
                    self.cursor_position =
                        (self.cursor_position + 1).min(self.domain.chars().count());
                    return true;
                }
                _ => {}
            }
        }

        match key {
            KeyCode::Up => {
                self.selected = self.selected.saturating_sub(1);
            }
            KeyCode::Down => {
                let max = if self.current_tool.is_some() {
                    0
                } else if self.current_category.is_some() {
                    9
                } else {
                    7
                };

                self.selected = (self.selected + 1).min(max);
            }
            KeyCode::Left => {
                if self.current_category.is_none() && self.current_tool.is_none() {
                    self.selected = self.selected.saturating_sub(4);
                }
            }
            KeyCode::Right => {
                if self.current_category.is_none() && self.current_tool.is_none() {
                    self.selected = (self.selected + 4).min(7);
                }
            }
            KeyCode::Char('q') => return false,
            KeyCode::Esc => {
                if self.current_tool.is_some() {
                    self.current_tool = None;
                    self.selected = 0;
                } else if self.current_category.is_some() {
                    self.current_category = None;
                    self.selected = 0;
                } else {
                    return false;
                }
            }
            KeyCode::Enter => {
                if let Some(category) = self.current_category {
                    if self.current_tool.is_none() {
                        self.current_tool = Some(self.selected);
                    }
                } else {
                    self.current_category = Some(self.selected);
                    self.selected = 0;
                }
            }
            _ => {}
        }

        true
    }
}

use crate::{
    rdap::client::{self, WhoisData},
    screens::whois_lookup,
};
use ratatui::crossterm::event::KeyCode;

pub enum LookupRequest {
    Dns(String),
    Whois(String),
}

pub struct App {
    pub selected: usize,
    pub current_category: Option<usize>,
    pub current_tool: Option<usize>,
    pub domain: String,
    pub cursor_position: usize,
    pub is_loading: bool,
    pub loading_frame: usize,
    pub dns_ipv4: Vec<String>,
    pub dns_ipv6: Vec<String>,
    pub lookup_error: Option<String>,
    pub lookup_request: Option<LookupRequest>,
    pub whois_data: Option<WhoisData>,
}

impl App {
    pub fn new() -> Self {
        Self {
            selected: 0,
            current_category: None,
            current_tool: None,
            domain: String::new(),
            cursor_position: 0,
            is_loading: false,
            loading_frame: 0,
            dns_ipv4: Vec::new(),
            dns_ipv6: Vec::new(),
            lookup_error: None,
            lookup_request: None,
            whois_data: None,
        }
    }

    pub fn handle_key(&mut self, key: KeyCode) -> bool {
        if self.current_category == Some(0)
            && (self.current_tool == Some(0) || self.current_tool == Some(1))
        {
            match key {
                KeyCode::Enter => {
                    if self.is_valid_domain() {
                        self.is_loading = true;
                        self.dns_ipv4.clear();
                        self.dns_ipv6.clear();
                        self.lookup_error = None;

                        match self.current_tool {
                            Some(0) => {
                                self.lookup_request = Some(LookupRequest::Dns(self.domain.clone()));
                            }
                            Some(1) => {
                                self.lookup_request =
                                    Some(LookupRequest::Whois(self.domain.clone()))
                            }
                            _ => {}
                        }
                    }
                    return true;
                }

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
                if self.current_tool.is_none() {
                    self.selected = self.selected.saturating_sub(1);
                }
            }

            KeyCode::Down => {
                if self.current_tool.is_none() {
                    let max = if self.current_category.is_some() {
                        9
                    } else {
                        7
                    };

                    self.selected = (self.selected + 1).min(max);
                }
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
                } else if self.current_category.is_some() {
                    self.current_category = None;
                    self.selected = 0;
                } else {
                    return false;
                }
            }

            KeyCode::Enter => {
                if self.current_category.is_some() {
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

    pub fn is_valid_domain(&self) -> bool {
        let domain = self.domain.trim();

        !domain.is_empty()
            && domain.contains('.')
            && !domain.starts_with('.')
            && !domain.ends_with('.')
            && !domain.contains("..")
            && !domain.contains("://")
            && !domain.contains('/')
    }
}

use ratatui::crossterm::event::KeyCode;

/// Single-line text field, the cursor counts characters
#[derive(Debug, Default)]
pub struct TextInput {
    value: String,
    cursor: usize,
}

impl TextInput {
    pub fn value(&self) -> &str {
        &self.value
    }

    pub fn text_before_cursor(&self) -> &str {
        &self.value[..self.byte_offset()]
    }

    pub fn handle_key(&mut self, key: KeyCode) {
        match key {
            KeyCode::Char(c) => {
                self.value.insert(self.byte_offset(), c);
                self.cursor += 1;
            }
            KeyCode::Backspace if self.cursor > 0 => {
                self.cursor -= 1;
                self.value.remove(self.byte_offset());
            }
            KeyCode::Delete if self.byte_offset() < self.value.len() => {
                self.value.remove(self.byte_offset());
            }
            KeyCode::Left => self.cursor = self.cursor.saturating_sub(1),
            KeyCode::Right => self.cursor = (self.cursor + 1).min(self.value.chars().count()),
            _ => {}
        }
    }

    fn byte_offset(&self) -> usize {
        self.value
            .char_indices()
            .nth(self.cursor)
            .map_or(self.value.len(), |(index, _)| index)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn edits_multibyte_text() {
        let mut input = TextInput::default();
        for c in "cfé".chars() {
            input.handle_key(KeyCode::Char(c));
        }
        input.handle_key(KeyCode::Left);
        input.handle_key(KeyCode::Left);
        input.handle_key(KeyCode::Char('a'));
        assert_eq!(input.value(), "café");
        assert_eq!(input.text_before_cursor(), "ca");

        input.handle_key(KeyCode::Delete);
        input.handle_key(KeyCode::Backspace);
        assert_eq!(input.value(), "cé");
    }
}

use crossterm::event::{KeyCode, KeyEvent, KeyModifiers};

#[derive(Debug, PartialEq, Eq)]
pub enum InputMode {
    Write,
    Command,
}

#[derive(Debug, PartialEq, Eq)]
pub enum Focus {
    Input,
    Radios,
}

#[derive(Debug)]
pub struct App {
    pub input: String,
    pub cursor: usize, // character index
    pub options: Vec<String>,
    pub selected: usize,
    pub focus: Focus,
    pub should_quit: bool,
    pub mode: InputMode,
}

impl App {
    pub fn new() -> Self {
        Self {
            input: String::new(),
            cursor: 0,
            options: vec![
                "Option A".to_string(),
                "Option B".to_string(),
                "Option C".to_string(),
            ],
            selected: 0,
            focus: Focus::Input,
            should_quit: false,
            mode: InputMode::Command,
        }
    }

    pub fn get_mode(&self) -> &InputMode {
        &self.mode
    }

    pub fn on_key(&mut self, key: KeyEvent) {
        match self.mode {
            InputMode::Write => self.key_handler_write_mode(key),
            InputMode::Command => self.key_handler_command_mode(key),
        }
    }

    pub fn key_handler_command_mode(&mut self, key: KeyEvent) {
        match key.code {
            // exit on `q`
            KeyCode::Char('q') => {
                self.should_quit = true;
            }

            // go into write mode
            KeyCode::Char('i') | KeyCode::Insert => self.mode = InputMode::Write,
            _ => {}
        }
    }
    pub fn key_handler_write_mode(&mut self, key: KeyEvent) {
        match key.code {
            // go into command mode
            KeyCode::Esc => self.mode = InputMode::Command,
            KeyCode::Tab => self.toggle_focus(),
            KeyCode::BackTab => self.toggle_focus(),
            _ => match self.focus {
                Focus::Input => self.on_input_key(key),
                Focus::Radios => self.on_radio_key(key),
            },
        }
    }

    fn toggle_focus(&mut self) {
        self.focus = match self.focus {
            Focus::Input => Focus::Radios,
            Focus::Radios => Focus::Input,
        };
    }

    fn on_input_key(&mut self, key: KeyEvent) {
        match key.code {
            KeyCode::Char(c) => {
                // Ignore characters with Ctrl/Alt modifiers (except handled above).
                if !key.modifiers.contains(KeyModifiers::CONTROL)
                    && !key.modifiers.contains(KeyModifiers::ALT)
                {
                    self.insert_char(c);
                }
            }
            KeyCode::Backspace => self.backspace(),
            KeyCode::Delete => self.delete(),
            KeyCode::Left => self.move_cursor_left(),
            KeyCode::Right => self.move_cursor_right(),
            KeyCode::Home => self.cursor = 0,
            KeyCode::End => self.cursor = self.input.chars().count(),
            _ => {}
        }
    }

    fn on_radio_key(&mut self, key: KeyEvent) {
        match key.code {
            KeyCode::Up | KeyCode::Char('k') => self.prev_option(),
            KeyCode::Down | KeyCode::Char('j') => self.next_option(),
            KeyCode::Enter | KeyCode::Char(' ') => {
                // Selection is already tracked by `selected`; Enter/Space confirms it.
                // This is a no-op hook point for future submit behavior.
            }
            _ => {}
        }
    }

    fn insert_char(&mut self, c: char) {
        let byte_index = self.byte_index();
        self.input.insert(byte_index, c);
        self.cursor += 1;
    }

    fn backspace(&mut self) {
        if self.cursor == 0 {
            return;
        }
        self.cursor -= 1;
        let byte_index = self.byte_index();
        self.input.remove(byte_index);
    }

    fn delete(&mut self) {
        let len = self.input.chars().count();
        if self.cursor >= len {
            return;
        }
        let byte_index = self.byte_index();
        self.input.remove(byte_index);
    }

    fn move_cursor_left(&mut self) {
        if self.cursor > 0 {
            self.cursor -= 1;
        }
    }

    fn move_cursor_right(&mut self) {
        let len = self.input.chars().count();
        if self.cursor < len {
            self.cursor += 1;
        }
    }

    fn prev_option(&mut self) {
        if self.selected == 0 {
            self.selected = self.options.len().saturating_sub(1);
        } else {
            self.selected -= 1;
        }
    }

    fn next_option(&mut self) {
        if self.options.is_empty() {
            return;
        }
        self.selected = (self.selected + 1) % self.options.len();
    }

    /// Returns the byte index corresponding to the current character cursor.
    fn byte_index(&self) -> usize {
        self.input
            .char_indices()
            .map(|(i, _)| i)
            .nth(self.cursor)
            .unwrap_or(self.input.len())
    }

    pub fn selected_option(&self) -> Option<&str> {
        self.options.get(self.selected).map(String::as_str)
    }
}

impl Default for App {
    fn default() -> Self {
        Self::new()
    }
}

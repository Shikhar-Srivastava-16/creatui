/// A single-line editable text field used by the TUI.
///
/// Each string field in `CmdConfig` is represented by one `TextField` instance.
#[derive(Debug, Clone)]
pub struct TextField {
    label: &'static str,
    value: String,
    cursor: usize, // character index
    required: bool,
    placeholder: &'static str,
}

impl TextField {
    pub fn new(label: &'static str, required: bool, placeholder: &'static str) -> Self {
        Self {
            label,
            value: String::new(),
            cursor: 0,
            required,
            placeholder,
        }
    }

    // --- getters ---

    pub fn label(&self) -> &'static str {
        self.label
    }

    pub fn value(&self) -> &str {
        &self.value
    }

    pub fn cursor(&self) -> usize {
        self.cursor
    }

    pub fn required(&self) -> bool {
        self.required
    }

    pub fn placeholder(&self) -> &'static str {
        self.placeholder
    }

    pub fn is_empty(&self) -> bool {
        self.value.is_empty()
    }

    /// Returns `Some(value)` when the field has content, or `None` when it is
    /// optional and empty. Required fields always return `Some`.
    pub fn optional_value(&self) -> Option<String> {
        if self.value.is_empty() {
            None
        } else {
            Some(self.value.clone())
        }
    }

    /// Returns the current value as an owned `String`.
    pub fn required_value(&self) -> String {
        self.value.clone()
    }

    // --- setters ---

    pub fn set_label(&mut self, label: &'static str) {
        self.label = label;
    }

    pub fn set_value(&mut self, value: impl Into<String>) {
        self.value = value.into();
        let len = self.value.chars().count();
        if self.cursor > len {
            self.cursor = len;
        }
    }

    pub fn set_cursor(&mut self, cursor: usize) {
        let len = self.value.chars().count();
        self.cursor = cursor.min(len);
    }

    pub fn set_required(&mut self, required: bool) {
        self.required = required;
    }

    pub fn set_placeholder(&mut self, placeholder: &'static str) {
        self.placeholder = placeholder;
    }

    pub fn clear(&mut self) {
        self.value.clear();
        self.cursor = 0;
    }

    // --- editing ---

    pub fn insert_char(&mut self, c: char) {
        let byte_index = self.byte_index();
        self.value.insert(byte_index, c);
        self.cursor += 1;
    }

    pub fn backspace(&mut self) {
        if self.cursor == 0 {
            return;
        }
        self.cursor -= 1;
        let byte_index = self.byte_index();
        self.value.remove(byte_index);
    }

    pub fn delete(&mut self) {
        let len = self.value.chars().count();
        if self.cursor >= len {
            return;
        }
        let byte_index = self.byte_index();
        self.value.remove(byte_index);
    }

    pub fn move_left(&mut self) {
        if self.cursor > 0 {
            self.cursor -= 1;
        }
    }

    pub fn move_right(&mut self) {
        let len = self.value.chars().count();
        if self.cursor < len {
            self.cursor += 1;
        }
    }

    pub fn move_home(&mut self) {
        self.cursor = 0;
    }

    pub fn move_end(&mut self) {
        self.cursor = self.value.chars().count();
    }

    fn byte_index(&self) -> usize {
        self.value
            .char_indices()
            .map(|(i, _)| i)
            .nth(self.cursor)
            .unwrap_or(self.value.len())
    }
}

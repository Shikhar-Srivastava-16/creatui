use crossterm::event::{KeyCode, KeyEvent, KeyModifiers};

use crate::cmd::{CmdConfig, Vis};
use crate::text_field::TextField;

/// Identifies which `CmdConfig` string field a `TextField` corresponds to.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum FieldKey {
    RepoName,
    RepoDescription,
    Gitignore,
    HomePage,
    License,
    RemoteName,
    LocalPath,
    OwnerTeam,
    TemplateRepo,
}

impl FieldKey {
    pub const ALL: [FieldKey; 9] = [
        FieldKey::RepoName,
        FieldKey::RepoDescription,
        FieldKey::Gitignore,
        FieldKey::HomePage,
        FieldKey::License,
        FieldKey::RemoteName,
        FieldKey::LocalPath,
        FieldKey::OwnerTeam,
        FieldKey::TemplateRepo,
    ];

    pub fn label(self) -> &'static str {
        match self {
            FieldKey::RepoName => "Repository name",
            FieldKey::RepoDescription => "Description",
            FieldKey::Gitignore => "Gitignore template",
            FieldKey::HomePage => "Homepage URL",
            FieldKey::License => "License",
            FieldKey::RemoteName => "Remote name",
            FieldKey::LocalPath => "Source path",
            FieldKey::OwnerTeam => "Team / owner",
            FieldKey::TemplateRepo => "Template repository",
        }
    }

    pub fn required(self) -> bool {
        matches!(self, FieldKey::RepoName | FieldKey::OwnerTeam)
    }

    pub fn placeholder(self) -> &'static str {
        match self {
            FieldKey::RepoName => "owner/name",
            FieldKey::RepoDescription => "optional description",
            FieldKey::Gitignore => "e.g. Rust, Node",
            FieldKey::HomePage => "https://...",
            FieldKey::License => "e.g. mit, apache-2.0",
            FieldKey::RemoteName => "origin",
            FieldKey::LocalPath => ".",
            FieldKey::OwnerTeam => "team name (passed as -t)",
            FieldKey::TemplateRepo => "owner/template",
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum InputMode {
    Write,
    Command,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Focus {
    Fields,
    Visibility,
}

#[derive(Debug)]
pub struct App {
    fields: Vec<TextField>,
    field_keys: Vec<FieldKey>,
    active_field: usize,
    visibility: Vis,
    focus: Focus,
    mode: InputMode,
    should_quit: bool,
}

impl App {
    pub fn new() -> Self {
        let field_keys = FieldKey::ALL.to_vec();
        let fields = field_keys
            .iter()
            .map(|key| TextField::new(key.label(), key.required(), key.placeholder()))
            .collect();

        Self {
            fields,
            field_keys,
            active_field: 0,
            visibility: Vis::Pub,
            focus: Focus::Fields,
            mode: InputMode::Command,
            should_quit: false,
        }
    }

    // --- getters ---

    pub fn fields(&self) -> &[TextField] {
        &self.fields
    }

    // pub fn fields_mut(&mut self) -> &mut [TextField] {
    //     &mut self.fields
    // }

    // pub fn field_keys(&self) -> &[FieldKey] {
    //     &self.field_keys
    // }

    pub fn active_field(&self) -> usize {
        self.active_field
    }

    // pub fn active_field_key(&self) -> Option<FieldKey> {
    //     self.field_keys.get(self.active_field).copied()
    // }

    pub fn active_text_field(&self) -> Option<&TextField> {
        self.fields.get(self.active_field)
    }

    pub fn active_text_field_mut(&mut self) -> Option<&mut TextField> {
        self.fields.get_mut(self.active_field)
    }

    pub fn visibility(&self) -> Vis {
        self.visibility
    }

    pub fn focus(&self) -> Focus {
        self.focus
    }

    pub fn mode(&self) -> InputMode {
        self.mode
    }

    pub fn should_quit(&self) -> bool {
        self.should_quit
    }

    // --- setters ---

    // pub fn set_active_field(&mut self, index: usize) {
    //     if !self.fields.is_empty() {
    //         self.active_field = index.min(self.fields.len() - 1);
    //     }
    // }

    // pub fn set_visibility(&mut self, visibility: Vis) {
    //     self.visibility = visibility;
    // }

    // pub fn set_focus(&mut self, focus: Focus) {
    //     self.focus = focus;
    // }

    // pub fn set_mode(&mut self, mode: InputMode) {
    //     self.mode = mode;
    // }

    // pub fn set_should_quit(&mut self, should_quit: bool) {
    //     self.should_quit = should_quit;
    // }

    /// Build a `CmdConfig` from the current text field values and visibility.
    pub fn to_cmd_config(&self) -> CmdConfig {
        let mut cfg = CmdConfig::new();

        for (key, field) in self.field_keys.iter().copied().zip(self.fields.iter()) {
            match key {
                FieldKey::RepoName => cfg.set_repo_name(field.required_value()),
                FieldKey::RepoDescription => cfg.set_repo_description(field.optional_value()),
                FieldKey::Gitignore => cfg.set_gitignore(field.optional_value()),
                FieldKey::HomePage => cfg.set_homepage(field.optional_value()),
                FieldKey::License => cfg.set_license(field.optional_value()),
                FieldKey::RemoteName => cfg.set_remote_name(field.optional_value()),
                FieldKey::LocalPath => cfg.set_local_path(field.optional_value()),
                FieldKey::OwnerTeam => cfg.set_owner_team(field.required_value()),
                FieldKey::TemplateRepo => cfg.set_template_repo(field.optional_value()),
            }
        }

        cfg.set_repo_visibility(self.visibility);
        cfg
    }

    // --- input handling ---

    pub fn on_key(&mut self, key: KeyEvent) {
        match self.mode {
            InputMode::Write => self.key_handler_write_mode(key),
            InputMode::Command => self.key_handler_command_mode(key),
        }
    }

    fn key_handler_command_mode(&mut self, key: KeyEvent) {
        match key.code {
            KeyCode::Char('q') => self.should_quit = true,
            KeyCode::Char('i') | KeyCode::Insert | KeyCode::Enter => {
                if self.focus == Focus::Fields {
                    self.mode = InputMode::Write;
                } else {
                    self.toggle_visibility();
                }
            }
            KeyCode::Tab | KeyCode::BackTab => self.toggle_focus(),
            KeyCode::Up | KeyCode::Char('k') => self.move_up(),
            KeyCode::Down | KeyCode::Char('j') => self.move_down(),
            KeyCode::Char('g') => self.active_field = 0,
            KeyCode::Char('G') => {
                if !self.fields.is_empty() {
                    self.active_field = self.fields.len() - 1;
                }
            }
            KeyCode::Char('w') => {
                let cmd_conf = self.to_cmd_config();
                match cmd_conf.run() {
                    Err(a) => eprintln!("err: {}", a),
                    Ok(res) => eprintln!("res: {:#?}", res),
                };
            }
            _ => {}
        }
    }

    fn key_handler_write_mode(&mut self, key: KeyEvent) {
        match key.code {
            KeyCode::Esc => self.mode = InputMode::Command,
            KeyCode::Tab => self.toggle_focus(),
            KeyCode::BackTab => self.toggle_focus(),
            _ => match self.focus {
                Focus::Fields => self.on_field_key(key),
                Focus::Visibility => self.on_visibility_key(key),
            },
        }
    }

    fn on_field_key(&mut self, key: KeyEvent) {
        let Some(field) = self.active_text_field_mut() else {
            return;
        };

        match key.code {
            KeyCode::Char(c) => {
                if !key.modifiers.contains(KeyModifiers::CONTROL)
                    && !key.modifiers.contains(KeyModifiers::ALT)
                {
                    field.insert_char(c);
                }
            }
            KeyCode::Backspace => field.backspace(),
            KeyCode::Delete => field.delete(),
            KeyCode::Left => field.move_left(),
            KeyCode::Right => field.move_right(),
            KeyCode::Home => field.move_home(),
            KeyCode::End => field.move_end(),
            KeyCode::Up => self.move_up(),
            KeyCode::Down => self.move_down(),
            _ => {}
        }
    }

    fn on_visibility_key(&mut self, key: KeyEvent) {
        match key.code {
            KeyCode::Up | KeyCode::Char('k') | KeyCode::Left => self.toggle_visibility(),
            KeyCode::Down | KeyCode::Char('j') | KeyCode::Right => self.toggle_visibility(),
            KeyCode::Char(' ') | KeyCode::Enter => self.toggle_visibility(),
            _ => {}
        }
    }

    fn toggle_focus(&mut self) {
        self.focus = match self.focus {
            Focus::Fields => Focus::Visibility,
            Focus::Visibility => Focus::Fields,
        };
    }

    fn move_up(&mut self) {
        match self.focus {
            Focus::Fields => {
                if self.active_field > 0 {
                    self.active_field -= 1;
                }
            }
            Focus::Visibility => self.toggle_visibility(),
        }
    }

    fn move_down(&mut self) {
        match self.focus {
            Focus::Fields => {
                if self.active_field + 1 < self.fields.len() {
                    self.active_field += 1;
                }
            }
            Focus::Visibility => self.toggle_visibility(),
        }
    }

    fn toggle_visibility(&mut self) {
        self.visibility = match self.visibility {
            Vis::Pub => Vis::Priv,
            Vis::Priv => Vis::Pub,
        };
    }
}

impl Default for App {
    fn default() -> Self {
        Self::new()
    }
}

use crate::io::Error;
use std::process::Command;
use std::process::Output;

/// Visibility of a repo can be one of two options
#[derive(Debug, PartialEq, Eq, Default, Clone, Copy)]
pub enum Vis {
    /// Public repositories are available to everyone
    #[default]
    Pub,
    /// Private repos are invite-only
    Priv,
}

// variants with 'dynamic' or 'needs verification' will, in future, by validated and only shown if
// needed. Dynamic Radio Buttons or lists have options that are determined by some dynamic property
// some need checking/validation, such as email or URL

/// Input factors for the gh repo create tool
/// The `repo create` format is as follows:
///      gh repo create [<name>] [flags]
///      <name> : String
///      flags:
#[derive(Debug, PartialEq, Eq, Default, Clone)]
pub struct CmdConfig {
    /// Name of the repository
    repo_name: String,

    /// --add-readme
    /// Add a README file to the new repository
    /// Type: Switch
    should_add_readme: bool,

    ///-c, --clone
    /// Clone the new repository to the current directory
    /// type: switch
    should_clone: bool,

    ///-d, --description
    /// Description of the repository
    /// Type: string,  None => do not add
    repo_description: Option<String>,

    ///    --disable-issues
    //    Disable issues in the new repository
    /// Type: switch
    should_disable_issues: bool,

    ///    --disable-wiki
    ///    Disable wiki in the new repository
    ///    Type: switch
    should_disable_wiki: bool,

    ///-g, --gitignore string
    /// Specify a gitignore template for the repository
    /// Type: String (future: dyn radio/list); None => do not add
    gitignore: Option<String>,

    ///-h, --homepage URL
    /// Repository home page URL
    /// Type: String (needs to be checked); None => do not add
    home_page: Option<String>,

    ///    --include-all-branches
    ///    Include all branches from template repository
    ///    Type: switch
    should_include_branches: bool,

    ///    --internal
    ///    Make the new repository internal
    ///    Type: switch
    should_internal: bool,

    ///-l, --license string
    /// specify an Open Source license for the repository
    /// Radio; None => do not add
    license: Option<String>,

    ///    --private | --public
    ///    Visibility
    ///    Type: Radio
    repo_visibility: Vis,

    /// --push
    /// Push local commits to the new repository
    /// Type: Switch (future: needs verification)
    should_push_local: bool,

    ///-r, --remote string
    /// Specify remote name for the new repository
    /// string; None => `origin'
    remote_name: Option<String>,

    ///-s, --source string
    /// Specify path to local repository to use as source
    /// Type: String; None => .
    local_path: Option<String>,

    ///-t, --team name
    /// The name of the organization team to be granted access
    /// type: string (future: dynamic list)
    owner_team: String,

    ///-p, --template repository
    /// Make the new repository based on a template repository
    /// Type: String; None => no template
    template_repo: Option<String>,
}

/// Getters and Setters for the CmdConfig
impl CmdConfig {
    pub fn new() -> Self {
        Self::default()
    }

    // --- getters ---

    // pub fn repo_name(&self) -> &str {
    //     &self.repo_name
    // }

    // pub fn should_add_readme(&self) -> bool {
    //     self.should_add_readme
    // }

    // pub fn should_clone(&self) -> bool {
    //     self.should_clone
    // }

    // pub fn repo_description(&self) -> Option<&str> {
    //     self.repo_description.as_deref()
    // }

    // pub fn should_disable_issues(&self) -> bool {
    //     self.should_disable_issues
    // }

    // pub fn should_disable_wiki(&self) -> bool {
    //     self.should_disable_wiki
    // }

    // pub fn gitignore(&self) -> Option<&str> {
    //     self.gitignore.as_deref()
    // }

    // pub fn homepage(&self) -> Option<&str> {
    //     self.home_page.as_deref()
    // }

    // pub fn should_include_branches(&self) -> bool {
    //     self.should_include_branches
    // }

    // pub fn should_internal(&self) -> bool {
    //     self.should_internal
    // }

    // pub fn license(&self) -> Option<&str> {
    //     self.license.as_deref()
    // }

    // pub fn repo_visibility(&self) -> Vis {
    //     self.repo_visibility
    // }

    // pub fn should_push_local(&self) -> bool {
    //     self.should_push_local
    // }

    // pub fn remote_name(&self) -> Option<&str> {
    //     self.remote_name.as_deref()
    // }

    // pub fn local_path(&self) -> Option<&str> {
    //     self.local_path.as_deref()
    // }

    // pub fn owner_team(&self) -> &str {
    //     &self.owner_team
    // }

    // pub fn template_repo(&self) -> Option<&str> {
    //     self.template_repo.as_deref()
    // }

    // --- setters ---

    pub fn set_repo_name(&mut self, value: impl Into<String>) {
        self.repo_name = value.into();
    }

    pub fn set_should_add_readme(&mut self, value: bool) {
        self.should_add_readme = value;
    }

    pub fn set_should_clone(&mut self, value: bool) {
        self.should_clone = value;
    }

    pub fn set_repo_description(&mut self, value: Option<String>) {
        self.repo_description = value;
    }

    pub fn set_should_disable_issues(&mut self, value: bool) {
        self.should_disable_issues = value;
    }

    pub fn set_should_disable_wiki(&mut self, value: bool) {
        self.should_disable_wiki = value;
    }

    pub fn set_gitignore(&mut self, value: Option<String>) {
        self.gitignore = value;
    }

    pub fn set_homepage(&mut self, value: Option<String>) {
        self.home_page = value;
    }

    pub fn set_should_include_branches(&mut self, value: bool) {
        self.should_include_branches = value;
    }

    pub fn set_should_internal(&mut self, value: bool) {
        self.should_internal = value;
    }

    pub fn set_license(&mut self, value: Option<String>) {
        self.license = value;
    }

    pub fn set_repo_visibility(&mut self, value: Vis) {
        self.repo_visibility = value;
    }

    pub fn set_should_push_local(&mut self, value: bool) {
        self.should_push_local = value;
    }

    pub fn set_remote_name(&mut self, value: Option<String>) {
        self.remote_name = value;
    }

    pub fn set_local_path(&mut self, value: Option<String>) {
        self.local_path = value;
    }

    pub fn set_owner_team(&mut self, value: impl Into<String>) {
        self.owner_team = value.into();
    }

    pub fn set_template_repo(&mut self, value: Option<String>) {
        self.template_repo = value;
    }
}

/// for running
impl CmdConfig {
    fn to_cmd(&self) -> Command {
        let mut cmd: Command = Command::new("gh");
        cmd.args(["repo", "create", &self.repo_name, "-t", &self.owner_team]);

        // add description
        if let Some(desc) = &self.repo_description {
            cmd.args(["-d", desc]);
        }
        // add license
        if let Some(lic) = &self.license {
            cmd.args(["-l", lic]);
        }
        // add remote
        if let Some(r) = &self.remote_name {
            cmd.args(["-r", r]);
        }
        // add src
        if let Some(r) = &self.local_path {
            cmd.args(["-s", r]);
        }

        //         -p, --template repository    Make the new repository based on a template repository
        if let Some(t) = &self.template_repo {
            cmd.args(["-t", t]);
        }
        //         -g, --gitignore string       Specify a gitignore template for the repository
        if let Some(gig) = &self.gitignore {
            cmd.args(["-g", gig]);
        }
        //         -h, --homepage URL           Repository home page URL
        if let Some(url) = &self.home_page {
            cmd.args(["-h", url]);
        }

        // --disable-issues         Disable issues in the new repository
        if self.should_disable_issues {
            cmd.arg("--disable-issues");
        }
        // --disable-wiki           Disable wiki in the new repository
        if self.should_disable_wiki {
            cmd.arg("--disable-wiki");
        }
        // --include-all-branches   Include all branches from template repository
        if self.should_include_branches {
            cmd.arg("--include");
        }
        // --add-readme             Add a README file to the new repository
        if self.should_disable_issues {
            cmd.arg("--add-readme");
        }
        // --internal               Make the new repository internal
        if self.should_internal {
            cmd.arg("--internal");
        }
        // visibility
        match &self.repo_visibility {
            // --private                Make the new repository private
            Vis::Priv => cmd.arg("--private"),
            // --public                 Make the new repository public
            Vis::Pub => cmd.arg("--public"),
        };
        // --push                   Push local commits to the new repository
        if self.should_push_local {
            cmd.arg("--push");
        }
        // -c, --clone                  Clone the new repository to the current directory
        if self.should_clone {
            cmd.arg("-c");
        }

        cmd
    }

    pub fn run(&self) -> Result<Output, Error> {
        let mut command = self.to_cmd();
        command.output()
    }
}

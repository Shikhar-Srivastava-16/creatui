use std::process::Command;

/// Visibility of a repo can be one of two options
#[derive(Debug, PartialEq, Eq)]
pub enum Vis {
    /// Public repositories are available to everyone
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
#[derive(Debug, PartialEq, Eq)]
pub struct CmdConfig {
    /// Name of the repository
    RepoName: String,

    /// --add-readme
    /// Add a README file to the new repository
    /// Type: Switch
    ShouldAddReadme: bool,

    ///-c, --clone                  
    /// Clone the new repository to the current directory
    /// type: switch
    ShouldClone: bool,

    ///-d, --description
    /// Description of the repository
    /// Type: string,  None => do not add
    RepoDescription: Option<String>,

    ///    --disable-issues         
    //    Disable issues in the new repository
    /// Type: switch
    ShouldDisableIssues: bool,

    ///    --disable-wiki           
    ///    Disable wiki in the new repository
    ///    Type: switch
    ShouldDisableWiki: bool,

    ///-g, --gitignore string       
    /// Specify a gitignore template for the repository
    /// Type: String (future: dyn radio/list); None => do not add
    Gitignore: Option<String>,

    ///-h, --homepage URL           
    /// Repository home page URL
    /// Type: String (needs to be checked); None => do not add
    HomePage: Option<String>,

    ///    --include-all-branches   
    ///    Include all branches from template repository
    ///    Type: switch
    should_include_branches: bool,

    ///    --internal               
    ///    Make the new repository internal
    ///    Type: switch
    should_internal: bool,

    ///-l, --license string         
    /// specify an Open Source License for the repository
    /// Radio; None => do not add
    License: Option<String>,

    ///    --private | --public
    ///    Visibility
    ///    Type: Radio
    RepoVisibility: Vis,

    /// --push
    /// Push local commits to the new repository
    /// Type: Switch (future: needs verification)
    ShouldPushLocal: bool,

    ///-r, --remote string
    /// Specify remote name for the new repository
    /// string; None => `origin'
    RemoteName: Option<String>,

    ///-s, --source string
    /// Specify path to local repository to use as source
    /// Type: String; None => .
    LocalPath: Option<String>,

    ///-t, --team name
    /// The name of the organization team to be granted access
    /// type: string (future: dynamic list)
    OwnerTeam: String,

    ///-p, --template repository    
    /// Make the new repository based on a template repository
    /// Type: String; None => no template
    TemplateRepo: Option<String>,
}

impl CmdConfig {
    pub fn to_cmd(&self) -> Command {
        let mut cmd: Command = Command::new("gh");
        cmd.args(["repo", "create", &self.RepoName, "-t", &self.OwnerTeam]);

        // add description
        if let Some(desc) = &self.RepoDescription {
            cmd.args(["-d", desc]);
        }
        // add license
        if let Some(lic) = &self.License {
            cmd.args(["-l", lic]);
        }
        // add remote
        if let Some(r) = &self.RemoteName {
            cmd.args(["-r", r]);
        }
        // add src
        if let Some(r) = &self.LocalPath {
            cmd.args(["-s", r]);
        }

        //         -p, --template repository    Make the new repository based on a template repository
        if let Some(t) = &self.TemplateRepo {
            cmd.args(["-t", t]);
        }
        //         -g, --gitignore string       Specify a gitignore template for the repository
        if let Some(gig) = &self.Gitignore {
            cmd.args(["-g", gig]);
        }
        //         -h, --homepage URL           Repository home page URL
        if let Some(url) = &self.HomePage {
            cmd.args(["-h", url]);
        }

        // --disable-issues         Disable issues in the new repository
        if self.ShouldDisableIssues {
            cmd.arg("--disable-issues");
        }
        // --disable-wiki           Disable wiki in the new repository
        if self.ShouldDisableWiki {
            cmd.arg("--disable-wiki");
        }
        // --include-all-branches   Include all branches from template repository
        if self.should_include_branches {
            cmd.arg("--include");
        }
        // --add-readme             Add a README file to the new repository
        if self.ShouldDisableIssues {
            cmd.arg("--add-readme");
        }
        // --internal               Make the new repository internal
        if self.should_internal {
            cmd.arg("--internal");
        }
        // visibility
        match &self.RepoVisibility {
            // --private                Make the new repository private
            Vis::Priv => cmd.arg("--private"),
            // --public                 Make the new repository public
            Vis::Pub => cmd.arg("--public"),
        };
        // --push                   Push local commits to the new repository
        if self.ShouldPushLocal {
            cmd.arg("--push");
        }
        // -c, --clone                  Clone the new repository to the current directory
        if self.ShouldClone {
            cmd.arg("-c");
        }

        cmd
    }
}

// impl CmdConfig {
//     fn to_string(&self) -> String {
//         format!(
//
//             ",
//             self.RepoName
//         )
//     }
// }

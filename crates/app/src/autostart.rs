//! The start with the login of the user (ADR 0271): the program in the tray at login, switched on
//! and off in the settings.
//!
//! The state lives in the operating system, not in a file of ours, so a person who removes the
//! entry in the task manager or in the system settings sees it off here as well. Windows: one
//! value in the `Run` key of the user (written with the system's `reg.exe`, because the registry
//! API needs `unsafe`, which the rules keep out of this program). macOS: a launch agent file in
//! `~/Library/LaunchAgents`. Other systems have no tray (ADR 0067) and no such entry.

use codeskimr_application::error::CodedError;
use codeskimr_codes::ErrorCode;

#[cfg(any(target_os = "macos", test))]
use std::path::{Path, PathBuf};

#[cfg(any(target_os = "macos", test))]
use crate::consts::{
    AUTOSTART_AGENT_FOLDER, AUTOSTART_FLAG, AUTOSTART_LABEL, AUTOSTART_PLIST_EXTENSION,
};

/// The entry of the start with the login.
pub trait Autostart: Send + Sync {
    /// Whether this system can start the program at login at all.
    fn supported(&self) -> bool;

    /// Whether the entry exists now.
    ///
    /// # Errors
    /// `APP-608` if the system cannot be asked.
    fn enabled(&self) -> Result<bool, CodedError>;

    /// Creates the entry (it then points at this program) or removes it.
    ///
    /// # Errors
    /// `APP-608` if the entry cannot be written or removed.
    fn set(&self, on: bool) -> Result<(), CodedError>;
}

/// The error of every failure of the entry.
fn failed() -> CodedError {
    CodedError::new(ErrorCode::AutostartFailed)
}

/// The text of a launch agent that starts `program` at login.
#[cfg(any(target_os = "macos", test))]
fn plist_text(program: &Path) -> String {
    let escape = |text: &str| {
        text.replace('&', "&amp;")
            .replace('<', "&lt;")
            .replace('>', "&gt;")
    };
    format!(
        concat!(
            "<?xml version=\"1.0\" encoding=\"UTF-8\"?>\n",
            "<!DOCTYPE plist PUBLIC \"-//Apple//DTD PLIST 1.0//EN\" ",
            "\"http://www.apple.com/DTDs/PropertyList-1.0.dtd\">\n",
            "<plist version=\"1.0\">\n<dict>\n",
            "  <key>Label</key>\n  <string>{label}</string>\n",
            "  <key>ProgramArguments</key>\n  <array>\n",
            "    <string>{program}</string>\n    <string>{flag}</string>\n  </array>\n",
            "  <key>RunAtLoad</key>\n  <true/>\n",
            "</dict>\n</plist>\n"
        ),
        label = AUTOSTART_LABEL,
        program = escape(&program.to_string_lossy()),
        flag = AUTOSTART_FLAG,
    )
}

/// The launch agent file inside `folder`.
#[cfg(any(target_os = "macos", test))]
fn plist_path(folder: &Path) -> PathBuf {
    // `with_extension` would replace the last part of the label, which has dots of its own.
    folder.join(format!("{AUTOSTART_LABEL}.{AUTOSTART_PLIST_EXTENSION}"))
}

/// The launch agent files of one user, in the folder `home/Library/LaunchAgents`.
#[cfg(any(target_os = "macos", test))]
struct LaunchAgent {
    folder: PathBuf,
    program: PathBuf,
}

#[cfg(any(target_os = "macos", test))]
impl LaunchAgent {
    /// The agent of the user with the home folder `home`, starting `program`.
    fn of_home(home: &Path, program: PathBuf) -> Self {
        Self {
            folder: AUTOSTART_AGENT_FOLDER
                .iter()
                .fold(home.to_path_buf(), |path, part| path.join(part)),
            program,
        }
    }

    fn enabled(&self) -> bool {
        plist_path(&self.folder).is_file()
    }

    fn set(&self, on: bool) -> Result<(), CodedError> {
        let file = plist_path(&self.folder);
        if !on {
            return match std::fs::remove_file(&file) {
                Err(error) if error.kind() != std::io::ErrorKind::NotFound => Err(failed()),
                _ => Ok(()),
            };
        }
        std::fs::create_dir_all(&self.folder).map_err(|_| failed())?;
        std::fs::write(&file, plist_text(&self.program)).map_err(|_| failed())
    }
}

/// The value of the `Run` entry: the program in quotes and the flag.
#[cfg(any(windows, test))]
fn run_value(program: &std::path::Path) -> String {
    format!(
        "\"{}\" {}",
        program.to_string_lossy(),
        crate::consts::AUTOSTART_FLAG
    )
}

/// The start entry of the operating system this program runs on.
#[derive(Debug, Default, Clone, Copy)]
pub struct SystemAutostart;

#[cfg(windows)]
impl SystemAutostart {
    /// `reg.exe` from the Windows folder, with no console window.
    fn reg() -> std::process::Command {
        use std::os::windows::process::CommandExt;
        let program = std::env::var_os(crate::consts::AUTOSTART_WINDOWS_ENV)
            .map(std::path::PathBuf::from)
            .map(|root| {
                crate::consts::AUTOSTART_REG_PROGRAM
                    .iter()
                    .fold(root, |path, part| path.join(part))
            })
            .unwrap_or_else(|| std::path::PathBuf::from(crate::consts::AUTOSTART_REG_PROGRAM[1]));
        let mut command = std::process::Command::new(program);
        command.creation_flags(crate::consts::CREATE_NO_WINDOW);
        command
    }

    fn succeeded(mut command: std::process::Command) -> bool {
        command.output().is_ok_and(|output| output.status.success())
    }
}

#[cfg(windows)]
impl Autostart for SystemAutostart {
    fn supported(&self) -> bool {
        true
    }

    fn enabled(&self) -> Result<bool, CodedError> {
        let mut command = Self::reg();
        command.args(["query", crate::consts::AUTOSTART_RUN_KEY, "/v"]);
        command.arg(crate::consts::AUTOSTART_NAME);
        Ok(Self::succeeded(command))
    }

    fn set(&self, on: bool) -> Result<(), CodedError> {
        use std::os::windows::process::CommandExt;
        let mut command = Self::reg();
        if on {
            let program = std::env::current_exe().map_err(|_| failed())?;
            command.args(["add", crate::consts::AUTOSTART_RUN_KEY, "/v"]);
            command.args([crate::consts::AUTOSTART_NAME, "/t", "REG_SZ", "/d"]);
            // The form of the command prompt, `"\"program\" flag"`, so that a path with blanks stays one.
            let value = run_value(&program).replace('"', "\\\"");
            command.raw_arg(format!("\"{value}\"")).arg("/f");
        } else if !self.enabled()? {
            return Ok(());
        } else {
            command.args(["delete", crate::consts::AUTOSTART_RUN_KEY, "/v"]);
            command.args([crate::consts::AUTOSTART_NAME, "/f"]);
        }
        if Self::succeeded(command) {
            Ok(())
        } else {
            Err(failed())
        }
    }
}

#[cfg(target_os = "macos")]
impl SystemAutostart {
    fn agent() -> Result<LaunchAgent, CodedError> {
        let home = std::env::var_os(crate::consts::AUTOSTART_HOME_ENV).ok_or_else(failed)?;
        let program = std::env::current_exe().map_err(|_| failed())?;
        Ok(LaunchAgent::of_home(Path::new(&home), program))
    }
}

#[cfg(target_os = "macos")]
impl Autostart for SystemAutostart {
    fn supported(&self) -> bool {
        true
    }

    fn enabled(&self) -> Result<bool, CodedError> {
        Ok(Self::agent()?.enabled())
    }

    fn set(&self, on: bool) -> Result<(), CodedError> {
        Self::agent()?.set(on)
    }
}

#[cfg(not(any(windows, target_os = "macos")))]
impl Autostart for SystemAutostart {
    fn supported(&self) -> bool {
        false
    }

    fn enabled(&self) -> Result<bool, CodedError> {
        Ok(false)
    }

    fn set(&self, _on: bool) -> Result<(), CodedError> {
        Err(failed())
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use codeskimr_codes::Coded;

    fn agent(home: &Path) -> LaunchAgent {
        LaunchAgent::of_home(home, PathBuf::from("/Apps/Code & Skim/codeskimr"))
    }

    #[test]
    fn the_run_value_quotes_the_program_and_adds_the_flag() {
        let value = run_value(Path::new(r"C:\Program Files\CodeSkimr\codeskimr.exe"));
        assert_eq!(
            value,
            r#""C:\Program Files\CodeSkimr\codeskimr.exe" --autostart"#
        );
    }

    #[test]
    fn the_plist_names_the_program_the_flag_and_the_start_at_login() {
        let text = plist_text(Path::new("/Apps/Code & Skim/codeskimr"));
        assert!(text.contains("<string>/Apps/Code &amp; Skim/codeskimr</string>"));
        assert!(text.contains("<string>--autostart</string>"));
        assert!(text.contains("<key>RunAtLoad</key>\n  <true/>"));
        assert!(text.contains("<string>app.codeskimr.start</string>"));
    }

    #[test]
    fn a_launch_agent_is_created_found_and_removed() {
        let home = tempfile::tempdir().unwrap();
        let agent = agent(home.path());
        assert!(!agent.enabled());
        agent.set(true).unwrap();
        assert!(agent.enabled());
        assert!(
            home.path()
                .join("Library/LaunchAgents/app.codeskimr.start.plist")
                .is_file()
        );
        agent.set(false).unwrap();
        assert!(!agent.enabled());
    }

    #[test]
    fn switching_off_what_is_off_is_no_failure() {
        let home = tempfile::tempdir().unwrap();
        assert!(agent(home.path()).set(false).is_ok());
    }

    #[test]
    fn a_folder_that_cannot_be_made_is_app_608() {
        let home = tempfile::tempdir().unwrap();
        let blocker = home.path().join("file");
        std::fs::write(&blocker, "").unwrap();
        let error = agent(&blocker).set(true).unwrap_err();
        assert_eq!(error.code(), ErrorCode::AutostartFailed);
    }
}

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

#[cfg(any(windows, target_os = "macos", test))]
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

    /// Points an entry that exists, but names another program than this one (the program was
    /// moved or replaced), at this program again. No entry stays no entry.
    ///
    /// # Errors
    /// `APP-608` if the entry cannot be read or written.
    fn refresh(&self) -> Result<(), CodedError> {
        Ok(())
    }
}

/// The path of the running program, as text: a path that is not valid text would be changed
/// silently in the entry, so it is refused.
#[cfg(any(windows, target_os = "macos"))]
fn current_program() -> Result<PathBuf, CodedError> {
    let program = std::env::current_exe().map_err(|_| failed())?;
    program.to_str().ok_or_else(failed)?;
    Ok(program)
}

/// `reg.exe` below the Windows folder `root`. Without a Windows folder there is no path: the bare
/// name would be searched in the folder of this program first, which anybody may write.
#[cfg(any(windows, test))]
fn reg_path(root: Option<std::ffi::OsString>) -> Result<PathBuf, CodedError> {
    let root = root.filter(|root| !root.is_empty()).ok_or_else(failed)?;
    Ok(crate::consts::AUTOSTART_REG_PROGRAM
        .iter()
        .fold(PathBuf::from(root), |path, part| path.join(part)))
}

/// Whether the output of `reg query` holds exactly this value of the entry.
#[cfg(any(windows, test))]
fn query_names(output: &str, value: &str) -> bool {
    output.contains(value)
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

    /// Writes the file again if it names another program.
    fn refresh(&self) -> Result<(), CodedError> {
        let file = plist_path(&self.folder);
        match std::fs::read_to_string(&file) {
            Ok(text) if text != plist_text(&self.program) => self.set(true),
            Ok(_) => Ok(()),
            Err(error) if error.kind() == std::io::ErrorKind::NotFound => Ok(()),
            Err(_) => Err(failed()),
        }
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
    fn reg() -> Result<std::process::Command, CodedError> {
        use std::os::windows::process::CommandExt;
        let program = reg_path(std::env::var_os(crate::consts::AUTOSTART_WINDOWS_ENV))?;
        let mut command = std::process::Command::new(program);
        command.creation_flags(crate::consts::CREATE_NO_WINDOW);
        Ok(command)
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
        let mut command = Self::reg()?;
        command.args(["query", crate::consts::AUTOSTART_RUN_KEY, "/v"]);
        command.arg(crate::consts::AUTOSTART_NAME);
        Ok(Self::succeeded(command))
    }

    fn set(&self, on: bool) -> Result<(), CodedError> {
        use std::os::windows::process::CommandExt;
        let mut command = Self::reg()?;
        if on {
            let program = current_program()?;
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

    fn refresh(&self) -> Result<(), CodedError> {
        if !self.enabled()? {
            return Ok(());
        }
        let mut command = Self::reg()?;
        command.args(["query", crate::consts::AUTOSTART_RUN_KEY, "/v"]);
        command.arg(crate::consts::AUTOSTART_NAME);
        let output = command.output().map_err(|_| failed())?;
        let value = run_value(&current_program()?);
        if query_names(&String::from_utf8_lossy(&output.stdout), &value) {
            Ok(())
        } else {
            self.set(true)
        }
    }
}

#[cfg(target_os = "macos")]
impl SystemAutostart {
    fn agent() -> Result<LaunchAgent, CodedError> {
        let home = std::env::var_os(crate::consts::AUTOSTART_HOME_ENV).ok_or_else(failed)?;
        let program = current_program()?;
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

    fn refresh(&self) -> Result<(), CodedError> {
        Self::agent()?.refresh()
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
    fn an_entry_of_a_moved_program_is_pointed_at_this_one_and_no_entry_stays_none() {
        let home = tempfile::tempdir().unwrap();
        let old = LaunchAgent::of_home(home.path(), PathBuf::from("/Old/codeskimr"));
        old.refresh().unwrap();
        assert!(!old.enabled());
        old.set(true).unwrap();
        let current = agent(home.path());
        current.refresh().unwrap();
        let text = std::fs::read_to_string(plist_path(&current.folder)).unwrap();
        assert_eq!(text, plist_text(&current.program));
    }

    #[test]
    fn reg_exe_is_taken_from_the_windows_folder_or_not_at_all() {
        let path = reg_path(Some("WinRoot".into())).unwrap();
        assert!(path.ends_with(Path::new("System32").join("reg.exe")));
        assert!(path.starts_with("WinRoot"));
        for missing in [None, Some(std::ffi::OsString::new())] {
            assert_eq!(
                reg_path(missing).unwrap_err().code(),
                ErrorCode::AutostartFailed
            );
        }
    }

    #[test]
    fn the_query_names_the_program_it_was_written_for() {
        let value = run_value(Path::new("C:/New/codeskimr.exe"));
        let output = format!("    CodeSkimr    REG_SZ    {value}\r\n");
        assert!(query_names(&output, &value));
        let old = run_value(Path::new("C:/Old/codeskimr.exe"));
        assert!(!query_names(&output, &old));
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

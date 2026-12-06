//! Gathering processes and connections from the system.
//!
//! [`Collector`] is the interface the report uses. [`NetstatCollector`]
//! implements it by running `netstat` and `tasklist`; each command's parser
//! lives in its own submodule. Tests use `fake::FakeCollector` instead.

#[cfg(test)]
pub(crate) mod fake;
mod netstat;
mod tasklist;

use std::collections::HashMap;
use std::process::Command;

use crate::error::{Result, VigilError};
use crate::model::{Connection, Process};

/// A source of connections and processes.
///
/// Each method returns what it collected plus a [`VigilError::Parse`] for
/// every entry it had to skip; a fatal problem (e.g. a command that won't
/// run) is an `Err`.
pub(crate) trait Collector {
    /// Every TCP and UDP connection or listening socket (IPv4 and IPv6).
    fn connections(&self) -> Result<(Vec<Connection>, Vec<VigilError>)>;

    /// The running processes, keyed by PID.
    fn processes(&self) -> Result<(HashMap<u32, Process>, Vec<VigilError>)>;
}

/// Collects by running `netstat -ano` and `tasklist /fo csv /nh` and parsing
/// their text output. The native Windows collector replaces it (#17).
pub(crate) struct NetstatCollector;

impl Collector for NetstatCollector {
    fn connections(&self) -> Result<(Vec<Connection>, Vec<VigilError>)> {
        let stdout = run_command("netstat", &["-ano"])?;
        Ok(netstat::parse(&stdout))
    }

    fn processes(&self) -> Result<(HashMap<u32, Process>, Vec<VigilError>)> {
        let stdout = run_command("tasklist", &["/fo", "csv", "/nh"])?;
        Ok(tasklist::parse(&stdout))
    }
}

/// Runs `program` with `args` and returns its stdout as text.
///
/// Fails with [`VigilError::Io`] if the program can't be started, or
/// [`VigilError::Command`] if it exits with a failure status.
fn run_command(program: &'static str, args: &[&str]) -> Result<String> {
    // `?` converts an `io::Error` into `VigilError::Io` through `From`.
    let output = Command::new(program).args(args).output()?;
    if !output.status.success() {
        return Err(VigilError::Command {
            program,
            status: output.status,
            stderr: String::from_utf8_lossy(&output.stderr).trim().to_string(),
        });
    }
    // Windows tools print in the console code page, not UTF-8. Lossy decoding
    // turns any non-UTF-8 bytes into U+FFFD instead of failing the whole run.
    Ok(String::from_utf8_lossy(&output.stdout).into_owned())
}

/// Returns the file name at the end of a Windows or Unix path,
/// e.g. `C:\Windows\System32\svchost.exe` -> `svchost.exe`.
///
/// Borrows `path` and returns a slice of it, so nothing is allocated.
#[allow(dead_code)] // tasklist gives no paths; used by the native process list (#14).
fn shorten_path(path: &str) -> &str {
    // Separators are single-byte ASCII, so `i + 1` is always a char boundary.
    match path.rfind(['\\', '/']) {
        Some(i) => &path[i + 1..],
        None => path,
    }
}

/// Removes a trailing `.exe` (any case) from a process name,
/// e.g. `chrome.exe` -> `chrome`.
///
/// Takes ownership so the buffer can be truncated in place without allocating.
#[allow(dead_code)] // Not used yet: vigil shows full image names, as tasklist does.
fn strip_exe_suffix(mut name: String) -> String {
    // `checked_sub` guards short names; `get` returns `None` on a non-char boundary.
    let has_exe = name
        .len()
        .checked_sub(4)
        .and_then(|start| name.get(start..))
        .is_some_and(|tail| tail.eq_ignore_ascii_case(".exe"));

    if has_exe {
        name.truncate(name.len() - 4);
    }
    name
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn shorten_path_windows() {
        assert_eq!(
            shorten_path(r"C:\Windows\System32\svchost.exe"),
            "svchost.exe"
        );
    }

    #[test]
    fn shorten_path_forward_slashes() {
        assert_eq!(shorten_path("C:/Program Files/app.exe"), "app.exe");
    }

    #[test]
    fn shorten_path_no_separator() {
        assert_eq!(shorten_path("System"), "System");
    }

    #[test]
    fn shorten_path_trailing_separator_is_empty() {
        assert_eq!(shorten_path(r"C:\Windows\"), "");
    }

    #[test]
    fn shorten_path_returns_slice_of_input() {
        let path = String::from(r"C:\tools\vigil.exe");
        let name = shorten_path(&path);
        // `name` points into `path`'s buffer, so nothing was copied.
        let offset = name.as_ptr() as usize - path.as_ptr() as usize;
        assert_eq!(&path[offset..], name);
    }

    #[test]
    fn strip_exe_suffix_removes_any_case() {
        assert_eq!(strip_exe_suffix(String::from("chrome.exe")), "chrome");
        assert_eq!(strip_exe_suffix(String::from("SVCHOST.EXE")), "SVCHOST");
    }

    #[test]
    fn strip_exe_suffix_leaves_other_names() {
        assert_eq!(strip_exe_suffix(String::from("System")), "System");
        assert_eq!(strip_exe_suffix(String::from("exe")), "exe");
        assert_eq!(strip_exe_suffix(String::from("")), "");
        assert_eq!(strip_exe_suffix(String::from("日本.exe")), "日本");
        assert_eq!(strip_exe_suffix(String::from("日本語")), "日本語");
    }
}

//! Everything vigil prints to the terminal.

use std::collections::HashMap;
use std::io::{self, Write};

use crate::error::VigilError;
use crate::model::{Connection, Process};

/// The version from Cargo.toml, baked in at compile time.
const VERSION: &str = env!("CARGO_PKG_VERSION");

/// Shown in place of a process name when a connection's PID isn't in the
/// process list (e.g. the process exited between `netstat` and `tasklist`).
const UNKNOWN_PROCESS: &str = "<unknown>";

/// Prints `vigil <version>`.
pub fn print_version() {
    println!("vigil {VERSION}");
}

/// Prints usage and options.
pub fn print_help() {
    println!(
        "vigil {VERSION}
Shows which processes on this machine have network connections.

Usage: vigil [OPTIONS]

Options:
-h, --help       Print this help
-V, --version    Print the version"
    );
}

/// Writes one `warning:` line per skipped entry. `run()` sends these to
/// stderr so they don't mix with the table on stdout.
pub(crate) fn write_warnings(out: &mut impl Write, warnings: &[VigilError]) -> io::Result<()> {
    for warning in warnings {
        writeln!(out, "warning: {warning}")?;
    }
    Ok(())
}

/// Writes a header and one row per connection, joined to its process by PID.
pub(crate) fn write_connections(
    out: &mut impl Write,
    connections: &[Connection],
    processes: &HashMap<u32, Process>,
) -> io::Result<()> {
    writeln!(
        out,
        "{:<5} {:<24} {:<24} {:<12} {:>6}  PROCESS",
        "PROTO", "LOCAL", "REMOTE", "STATE", "PID"
    )?;
    for conn in connections {
        // `get` returns `None` for an unknown PID instead of panicking like `processes[&pid]`.
        let process = processes.get(&conn.pid());
        writeln!(out, "{}", connection_line(conn, process))?;
    }
    Ok(())
}

/// Formats one connection as a table row.
fn connection_line(conn: &Connection, process: Option<&Process>) -> String {
    let remote = match conn.remote() {
        Some(addr) => addr.to_string(),
        None => String::from("*:*"),
    };
    let state = match conn.state() {
        Some(state) => state.to_string(),
        None => String::new(),
    };
    let name = match process {
        Some(process) => process.name.as_str(),
        None => UNKNOWN_PROCESS,
    };

    format!(
        "{:<5} {:<24} {:<24} {:<12} {:>6}  {name}",
        conn.protocol(),
        conn.local(),
        remote,
        state,
        conn.pid(),
    )
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::model::TcpState;

    fn chrome() -> Process {
        Process {
            pid: 1234,
            name: String::from("chrome.exe"),
            path: None,
        }
    }

    #[test]
    fn tcp_line_shows_all_columns() {
        let conn = Connection::tcp(
            "192.168.1.10:50000".parse().unwrap(),
            "142.250.80.46:443".parse().unwrap(),
            TcpState::Established,
            1234,
        );
        let line = connection_line(&conn, Some(&chrome()));
        assert_eq!(
            line,
            "TCP   192.168.1.10:50000       142.250.80.46:443        ESTABLISHED    1234  chrome.exe"
        );
    }

    #[test]
    fn udp_line_has_wildcard_remote_and_no_state() {
        let conn = Connection::udp("0.0.0.0:123".parse().unwrap(), None, 1234);
        let line = connection_line(&conn, Some(&chrome()));
        assert_eq!(
            line,
            "UDP   0.0.0.0:123              *:*                                     1234  chrome.exe"
        );
    }

    #[test]
    fn unknown_pid_is_labelled_not_panicked_on() {
        let conn = Connection::udp("0.0.0.0:123".parse().unwrap(), None, 99999);
        let processes = HashMap::from([(1234, chrome())]);

        let line = connection_line(&conn, processes.get(&conn.pid()));
        assert!(line.ends_with(UNKNOWN_PROCESS));
    }
}

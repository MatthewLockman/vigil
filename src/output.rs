//! Everything vigil prints to the terminal.

use std::io::{self, Write};

use crate::error::VigilError;
use crate::report::{ProcessCount, Row};

/// The version from Cargo.toml, baked in at compile time.
const VERSION: &str = env!("CARGO_PKG_VERSION");

/// Column headers of the connection table.
const HEADERS: [&str; 6] = ["PROTO", "LOCAL", "REMOTE", "STATE", "PID", "PROCESS"];

/// Prints `vigil <version>`.
pub(crate) fn print_version() {
    println!("vigil {VERSION}");
}

/// Prints usage and options.
pub(crate) fn print_help() {
    println!(
        "vigil {VERSION}
Shows which processes on this machine have network connections.

Usage: vigil [OPTIONS]

Options:
      --pid <PID>          Only show connections owned by this process
      --proto <PROTOCOL>   Only show tcp or udp connections
      --sort <KEY>         Sort rows by pid, process or remote
      --summary            Show connection counts per process instead of the table
  -h, --help               Print this help
  -V, --version            Print the version"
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

/// Writes the connection table: a header and one row per connection, with
/// each column as wide as its longest value so everything lines up.
pub(crate) fn write_table(out: &mut impl Write, rows: &[Row]) -> io::Result<()> {
    let cells: Vec<[String; 6]> = rows.iter().map(row_cells).collect();
    let header = HEADERS.map(String::from);

    // Start from the header widths and widen each column to fit every row.
    let widths = cells.iter().fold(HEADERS.map(width), |mut widths, row| {
        for (column, cell) in widths.iter_mut().zip(row) {
            *column = (*column).max(width(cell));
        }
        widths
    });

    write_table_row(out, &header, &widths)?;
    for row in &cells {
        write_table_row(out, row, &widths)?;
    }
    Ok(())
}

/// Writes connection counts per process, busiest first (as `summarize` sorted them).
pub(crate) fn write_summary(out: &mut impl Write, summary: &[ProcessCount]) -> io::Result<()> {
    writeln!(out, "CONNECTIONS      PID  PROCESS")?;
    for entry in summary {
        writeln!(
            out,
            "{:>11}  {:>7}  {}",
            entry.connections, entry.pid, entry.name
        )?;
    }
    Ok(())
}

/// The text of each column for one row.
fn row_cells(row: &Row) -> [String; 6] {
    let conn = row.conn;
    [
        conn.protocol().to_string(),
        conn.local().to_string(),
        conn.remote()
            .map_or_else(|| String::from("*:*"), |addr| addr.to_string()),
        conn.state()
            .map_or_else(String::new, |state| state.to_string()),
        conn.pid().to_string(),
        row.process_name().to_string(),
    ]
}

/// Display width of a cell. Counts characters, not bytes, to match how
/// `format!` pads.
fn width(cell: impl AsRef<str>) -> usize {
    cell.as_ref().chars().count()
}

/// Writes one table row: text columns left-aligned, PID right-aligned, and
/// the last column unpadded so lines have no trailing spaces.
fn write_table_row(out: &mut impl Write, cells: &[String; 6], w: &[usize; 6]) -> io::Result<()> {
    let [proto, local, remote, state, pid, process] = cells;
    writeln!(
        out,
        "{proto:<w0$}  {local:<w1$}  {remote:<w2$}  {state:<w3$}  {pid:>w4$}  {process}",
        w0 = w[0],
        w1 = w[1],
        w2 = w[2],
        w3 = w[3],
        w4 = w[4],
    )
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::model::{Connection, Process, TcpState};
    use crate::report::UNKNOWN_PROCESS;

    fn chrome() -> Process {
        Process {
            pid: 1234,
            name: String::from("chrome.exe"),
            path: None,
        }
    }

    fn table(rows: &[Row]) -> String {
        let mut out = Vec::new();
        write_table(&mut out, rows).unwrap();
        String::from_utf8(out).unwrap()
    }

    #[test]
    fn columns_fit_the_widest_value() {
        let chrome = chrome();
        let tcp = Connection::tcp(
            "192.168.1.10:50000".parse().unwrap(),
            "142.250.80.46:443".parse().unwrap(),
            TcpState::Established,
            1234,
        );
        let udp = Connection::udp(
            "[fe80::1c2b:3d4e:5f60:7182%8]:1900".parse().unwrap(),
            None,
            99999,
        );
        let rows = [
            Row {
                conn: &tcp,
                process: Some(&chrome),
            },
            Row {
                conn: &udp,
                process: None,
            },
        ];

        assert_eq!(
            table(&rows),
            "\
PROTO  LOCAL                               REMOTE             STATE          PID  PROCESS
TCP    192.168.1.10:50000                  142.250.80.46:443  ESTABLISHED   1234  chrome.exe
UDP    [fe80::1c2b:3d4e:5f60:7182%8]:1900  *:*                             99999  <unknown>
"
        );
    }

    #[test]
    fn unknown_pid_is_labelled_not_panicked_on() {
        let udp = Connection::udp("0.0.0.0:123".parse().unwrap(), None, 99999);
        let out = table(&[Row {
            conn: &udp,
            process: None,
        }]);
        assert!(out.lines().nth(1).unwrap().ends_with(UNKNOWN_PROCESS));
    }

    #[test]
    fn empty_table_is_just_the_header() {
        assert_eq!(table(&[]), "PROTO  LOCAL  REMOTE  STATE  PID  PROCESS\n");
    }
}

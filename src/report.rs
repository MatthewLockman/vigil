//! The connection report: collect, join, filter, sort or summarize, write.

use std::cmp::Ordering;
use std::collections::HashMap;
use std::io::Write;

use crate::collect::Collector;
use crate::config::{ReportOptions, SortKey};
use crate::error::Result;
use crate::model::{Connection, Process};
use crate::output;

/// Shown in place of a process name when a connection's PID isn't in the
/// process list (e.g. the process exited between the two collections).
pub(crate) const UNKNOWN_PROCESS: &str = "<unknown>";

/// One connection joined to its process.
///
/// Both fields borrow from the collected data (`'a`), so building rows,
/// filtering and sorting them never copies a connection or a process.
#[derive(Debug, Clone, Copy)]
pub(crate) struct Row<'a> {
    pub(crate) conn: &'a Connection,
    /// `None` if the PID wasn't in the process list.
    pub(crate) process: Option<&'a Process>,
}

impl<'a> Row<'a> {
    /// The process name, or [`UNKNOWN_PROCESS`]. Returns `&'a str`, borrowed
    /// from the process list rather than from `self`, so it outlives the row.
    pub(crate) fn process_name(&self) -> &'a str {
        self.process.map_or(UNKNOWN_PROCESS, |p| p.name.as_str())
    }
}

/// How many connections one process has.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) struct ProcessCount<'a> {
    pub(crate) pid: u32,
    pub(crate) name: &'a str,
    pub(crate) connections: usize,
}

/// Collects connections and processes from `collector`, writes any skipped
/// lines to `warnings`, then writes the report to `out`: the filtered (and
/// optionally sorted) table, or with `--summary`, connection counts per process.
///
/// Taking writers instead of printing directly lets `run()` pass stdout and
/// stderr, and lets tests pass a `Vec<u8>` and check exactly what was written.
///
/// Generic (`C: Collector`) vs trait object (`&dyn Collector`): with a generic,
/// the compiler builds a separate copy of this function for each collector
/// type ("monomorphization"), so calls are direct and can be inlined, but the
/// collector must be chosen at compile time and each type adds code. With
/// `&dyn Collector` there's one copy and each call goes through a vtable,
/// which lets the collector be picked at runtime (e.g. from a flag). Two calls
/// per report make the speed difference irrelevant here; generics are the
/// usual default until runtime choice is needed.
pub fn report<C: Collector>(
    collector: &C,
    options: &ReportOptions,
    out: &mut impl Write,
    warnings: &mut impl Write,
) -> Result<()> {
    let (connections, mut skipped) = collector.connections()?;
    let (processes, skipped_processes) = collector.processes()?;
    skipped.extend(skipped_processes);
    output::write_warnings(warnings, &skipped)?;

    let mut rows: Vec<Row> = connections
        .iter()
        .filter(|conn| matches(options, conn))
        .map(|conn| Row {
            conn,
            process: processes.get(&conn.pid()),
        })
        .collect();

    if options.summary {
        output::write_summary(out, &summarize(&rows))?;
    } else {
        if let Some(key) = options.sort {
            sort_rows(&mut rows, key);
        }
        output::write_table(out, &rows)?;
    }
    Ok(())
}

/// Whether `conn` passes the `--pid` and `--proto` filters. A filter that
/// wasn't given (`None`) lets everything through.
fn matches(options: &ReportOptions, conn: &Connection) -> bool {
    options.pid.is_none_or(|pid| pid == conn.pid())
        && options
            .protocol
            .is_none_or(|protocol| protocol == conn.protocol())
}

/// Sorts rows in place. The sorts are stable, so rows with equal keys keep
/// the collector's order.
fn sort_rows(rows: &mut [Row], key: SortKey) {
    match key {
        SortKey::Pid => rows.sort_by_key(|row| row.conn.pid()),
        // `Option<SocketAddr>` is ordered with `None` (unconnected UDP) first,
        // then IPv4 before IPv6, then by address and port.
        SortKey::Remote => rows.sort_by_key(|row| row.conn.remote()),
        SortKey::Process => rows.sort_by(|a, b| {
            cmp_ignore_ascii_case(a.process_name(), b.process_name())
                .then_with(|| a.conn.pid().cmp(&b.conn.pid()))
        }),
    }
}

/// Compares two strings as if both were lowercase, without allocating
/// lowercase copies: `Iterator::cmp` compares the two byte streams lazily.
fn cmp_ignore_ascii_case(a: &str, b: &str) -> Ordering {
    a.bytes()
        .map(|byte| byte.to_ascii_lowercase())
        .cmp(b.bytes().map(|byte| byte.to_ascii_lowercase()))
}

/// Counts connections per process (by PID, since several processes can share
/// a name), busiest first; ties are ordered by PID.
fn summarize<'a>(rows: &[Row<'a>]) -> Vec<ProcessCount<'a>> {
    let counts: HashMap<u32, ProcessCount<'a>> =
        rows.iter().fold(HashMap::new(), |mut counts, row| {
            counts
                .entry(row.conn.pid())
                .or_insert(ProcessCount {
                    pid: row.conn.pid(),
                    name: row.process_name(),
                    connections: 0,
                })
                .connections += 1;
            counts
        });

    let mut summary: Vec<ProcessCount> = counts.into_values().collect();
    summary.sort_by(|a, b| {
        b.connections
            .cmp(&a.connections)
            .then_with(|| a.pid.cmp(&b.pid))
    });
    summary
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::collect::FakeCollector;
    use crate::model::Protocol;

    /// Runs the report with `options` and returns (stdout, stderr) as text.
    fn run_report(options: &ReportOptions) -> (String, String) {
        let mut out = Vec::new();
        let mut warnings = Vec::new();
        report(&FakeCollector::sample(), options, &mut out, &mut warnings).unwrap();
        (
            String::from_utf8(out).unwrap(),
            String::from_utf8(warnings).unwrap(),
        )
    }

    /// The table rows (header removed) for `options`.
    fn rows(options: &ReportOptions) -> Vec<String> {
        run_report(options)
            .0
            .lines()
            .skip(1)
            .map(String::from)
            .collect()
    }

    #[test]
    fn writes_header_and_one_row_per_connection() {
        let (out, warnings) = run_report(&ReportOptions::default());
        let lines: Vec<&str> = out.lines().collect();

        assert_eq!(lines.len(), 1 + 4);
        assert!(lines[0].starts_with("PROTO"));
        assert!(warnings.is_empty());
    }

    #[test]
    fn joins_each_connection_to_its_process() {
        let lines = rows(&ReportOptions::default());
        assert!(lines[0].contains("LISTEN") && lines[0].ends_with("svchost.exe"));
        assert!(lines[1].contains("ESTABLISHED") && lines[1].ends_with("chrome.exe"));
        assert!(lines[2].starts_with("UDP") && lines[2].ends_with("chrome.exe"));
        assert!(lines[3].ends_with(UNKNOWN_PROCESS));
    }

    #[test]
    fn filters_by_pid() {
        let lines = rows(&ReportOptions {
            pid: Some(1234),
            ..Default::default()
        });
        assert_eq!(lines.len(), 2);
        assert!(lines.iter().all(|line| line.ends_with("chrome.exe")));
    }

    #[test]
    fn filters_by_protocol() {
        let lines = rows(&ReportOptions {
            protocol: Some(Protocol::Udp),
            ..Default::default()
        });
        assert_eq!(lines.len(), 2);
        assert!(lines.iter().all(|line| line.starts_with("UDP")));
    }

    #[test]
    fn filters_combine() {
        let lines = rows(&ReportOptions {
            pid: Some(1234),
            protocol: Some(Protocol::Tcp),
            ..Default::default()
        });
        assert_eq!(lines.len(), 1);
        assert!(lines[0].starts_with("TCP") && lines[0].ends_with("chrome.exe"));
    }

    #[test]
    fn filter_with_no_matches_leaves_only_the_header() {
        let (out, _) = run_report(&ReportOptions {
            pid: Some(4242),
            ..Default::default()
        });
        assert_eq!(out.lines().count(), 1);
    }

    #[test]
    fn sorts_by_pid() {
        let lines = rows(&ReportOptions {
            sort: Some(SortKey::Pid),
            ..Default::default()
        });
        let names: Vec<&str> = lines
            .iter()
            .map(|l| l.rsplit(' ').next().unwrap())
            .collect();
        // 1234 (two rows, original order kept), 1368, 99999
        assert_eq!(
            names,
            ["chrome.exe", "chrome.exe", "svchost.exe", UNKNOWN_PROCESS]
        );
    }

    #[test]
    fn sorts_by_process_name_ignoring_case() {
        assert_eq!(
            cmp_ignore_ascii_case("Code.exe", "chrome.exe"),
            Ordering::Greater
        );
        assert_eq!(
            cmp_ignore_ascii_case("SVCHOST.EXE", "svchost.exe"),
            Ordering::Equal
        );

        let lines = rows(&ReportOptions {
            sort: Some(SortKey::Process),
            ..Default::default()
        });
        let names: Vec<&str> = lines
            .iter()
            .map(|l| l.rsplit(' ').next().unwrap())
            .collect();
        // `<` sorts before letters, so unknown processes come first.
        assert_eq!(
            names,
            [UNKNOWN_PROCESS, "chrome.exe", "chrome.exe", "svchost.exe"]
        );
    }

    #[test]
    fn sorts_by_remote_with_unconnected_first() {
        let lines = rows(&ReportOptions {
            sort: Some(SortKey::Remote),
            ..Default::default()
        });
        // None (`*:*`), then 0.0.0.0:0, then the two rows talking to 203.0.113.46:443.
        assert!(lines[0].contains("*:*"));
        assert!(lines[1].contains("0.0.0.0:0"));
        assert!(lines[2].contains("203.0.113.46:443"));
        assert!(lines[3].contains("203.0.113.46:443"));
    }

    #[test]
    fn summary_counts_connections_per_process() {
        let (out, _) = run_report(&ReportOptions {
            summary: true,
            ..Default::default()
        });
        let lines: Vec<&str> = out.lines().collect();
        assert!(lines[0].contains("CONNECTIONS"));
        assert_eq!(lines.len(), 1 + 3);
        // Busiest first: chrome has 2; the others have 1 each, ordered by PID.
        assert!(lines[1].trim_start().starts_with('2') && lines[1].ends_with("chrome.exe"));
        assert!(lines[2].ends_with("svchost.exe"));
        assert!(lines[3].ends_with(UNKNOWN_PROCESS));
    }

    #[test]
    fn summary_respects_filters() {
        let (out, _) = run_report(&ReportOptions {
            summary: true,
            protocol: Some(Protocol::Tcp),
            ..Default::default()
        });
        assert_eq!(out.lines().count(), 1 + 2);
    }
}

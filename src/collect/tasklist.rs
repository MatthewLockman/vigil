//! Parser for `tasklist /fo csv /nh` output.
//!
//! ```text
//! "System Idle Process","0","Services","0","8 K"
//! "System","4","Services","0","20,528 K"
//! ```

use std::collections::HashMap;

use crate::error::{Result, VigilError};
use crate::model::Process;

const PROGRAM: &str = "tasklist";

/// Parses the full output of `tasklist /fo csv /nh` into processes keyed by PID.
///
/// Lines that aren't CSV entries (blank lines, `INFO:` messages) are skipped
/// on purpose. A CSV line that doesn't parse is skipped too, and returned as
/// a [`VigilError::Parse`] so the caller can report it.
pub(super) fn parse(output: &str) -> (HashMap<u32, Process>, Vec<VigilError>) {
    let mut processes = HashMap::new();
    let mut skipped = Vec::new();

    for line in output.lines() {
        match parse_line(line) {
            Ok(Some(process)) => {
                processes.insert(process.pid, process);
            }
            Ok(None) => {}
            Err(err) => skipped.push(err),
        }
    }
    (processes, skipped)
}

/// Parses one line.
///
/// Returns `Ok(None)` for lines that aren't CSV entries, and an error for
/// CSV lines that are malformed.
fn parse_line(line: &str) -> Result<Option<Process>> {
    let Some(record) = split_record(line)? else {
        return Ok(None);
    };
    let pid = record
        .pid
        .parse()
        .map_err(|_| VigilError::parse(PROGRAM, "invalid PID", line))?;

    Ok(Some(Process {
        pid,
        // The only copy: `record.name` borrows from `line`, but `Process` must own its name.
        name: record.name.to_string(),
        // tasklist doesn't report image paths; the native process list will (#14).
        path: None,
    }))
}

/// The fields of one tasklist entry that vigil uses, as unparsed text.
///
/// Both fields are slices of the original line, so the struct needs the
/// lifetime `'a`: it says a `Record` can't outlive the line it points into.
#[derive(Debug, PartialEq)]
struct Record<'a> {
    name: &'a str,
    pid: &'a str,
}

/// Splits a CSV line into a [`Record`] without copying any text.
///
/// The explicit `'a` ties the output to `line`: the returned `Record<'a>`
/// borrows from `line` and is valid only as long as `line` is.
fn split_record<'a>(line: &'a str) -> Result<Option<Record<'a>>> {
    // Every entry starts with a quoted image name; anything else isn't one.
    let Some(rest) = line.trim().strip_prefix('"') else {
        return Ok(None);
    };
    let inner = rest
        .strip_suffix('"')
        .ok_or_else(|| VigilError::parse(PROGRAM, "missing closing quote", line))?;

    // Memory usage contains commas ("20,528 K"), so split on the `","`
    // between fields rather than on every comma.
    let mut fields = inner.split("\",\"");
    // `split` always yields at least one item, so the name is always there.
    let name = fields.next().unwrap_or_default();
    let pid = fields
        .next()
        .ok_or_else(|| VigilError::parse(PROGRAM, "missing PID", line))?;

    Ok(Some(Record { name, pid }))
}

#[cfg(test)]
mod tests {
    use super::*;

    const SAMPLE: &str = "\
\"System Idle Process\",\"0\",\"Services\",\"0\",\"8 K\"\r
\"System\",\"4\",\"Services\",\"0\",\"20,528 K\"\r
\"chrome.exe\",\"1234\",\"Console\",\"1\",\"150,000 K\"\r
";

    /// Real `tasklist /fo csv /nh` output, trimmed to common Windows processes.
    const FIXTURE: &str = include_str!("../../tests/fixtures/tasklist.csv");

    #[test]
    fn parses_saved_tasklist_output() {
        let (procs, skipped) = parse(FIXTURE);
        assert!(skipped.is_empty(), "{skipped:?}");
        assert_eq!(procs.len(), 10);

        // Several processes can share a name; the PID keeps them apart.
        let svchosts = procs.values().filter(|p| p.name == "svchost.exe").count();
        assert_eq!(svchosts, 3);
        assert_eq!(procs[&0].name, "System Idle Process");
    }

    #[test]
    fn parses_processes_by_pid() {
        let (procs, skipped) = parse(SAMPLE);
        assert!(skipped.is_empty());
        assert_eq!(procs.len(), 3);
        assert_eq!(procs[&0].name, "System Idle Process");
        assert_eq!(procs[&4].name, "System");
        assert_eq!(procs[&1234].name, "chrome.exe");
        assert_eq!(procs[&1234].path, None);
    }

    #[test]
    fn non_entry_lines_are_ignored() {
        for line in [
            "",
            "INFO: No tasks are running which match the specified criteria.",
        ] {
            assert!(parse_line(line).unwrap().is_none(), "{line:?}");
        }
    }

    #[test]
    fn split_record_borrows_from_the_line() {
        let line = String::from("\"chrome.exe\",\"1234\",\"Console\",\"1\",\"150,000 K\"");
        let record = split_record(&line).unwrap().unwrap();
        assert_eq!(
            record,
            Record {
                name: "chrome.exe",
                pid: "1234"
            }
        );

        // `record.name` points into `line`'s buffer: nothing was copied.
        let start = line.as_ptr() as usize;
        let name = record.name.as_ptr() as usize;
        assert!(name > start && name < start + line.len());
    }

    /// Asserts that `line` is rejected with `expected` as the reason.
    fn assert_rejected(line: &str, expected: &str) {
        match parse_line(line) {
            Err(VigilError::Parse { reason, .. }) => assert_eq!(reason, expected, "{line:?}"),
            other => panic!("expected a parse error for {line:?}, got {other:?}"),
        }
    }

    #[test]
    fn malformed_entries_are_reported() {
        assert_rejected(
            "\"chrome.exe\",\"not-a-pid\",\"Console\",\"1\",\"1 K\"",
            "invalid PID",
        );
        assert_rejected("\"chrome.exe\"", "missing PID");
        assert_rejected("\"chrome.exe\",\"1234", "missing closing quote");
    }
}

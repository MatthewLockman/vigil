//! Parser for `tasklist /fo csv /nh` output.
//!
//! ```text
//! "System Idle Process","0","Services","0","8 K"
//! "System","4","Services","0","20,528 K"
//! ```

use std::collections::HashMap;

use crate::model::Process;

/// Parses the full output of `tasklist /fo csv /nh` into processes keyed by PID.
///
/// Lines that don't parse are skipped; reporting them comes with proper
/// error handling (#8).
pub(super) fn parse(output: &str) -> HashMap<u32, Process> {
    output
        .lines()
        .filter_map(parse_line)
        .map(|process| (process.pid, process))
        .collect()
}

/// Parses one CSV line, or returns `None` if it isn't a valid process entry.
fn parse_line(line: &str) -> Option<Process> {
    // Every field is quoted, and memory usage contains commas ("20,528 K"),
    // so split on the `","` between fields rather than on every comma.
    let inner = line.trim().strip_prefix('"')?.strip_suffix('"')?;
    let mut fields = inner.split("\",\"");

    let name = fields.next()?;
    let pid = fields.next()?.parse().ok()?;

    Some(Process {
        pid,
        name: name.to_string(),
        // tasklist doesn't report image paths; the native process list will (#14).
        path: None,
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    const SAMPLE: &str = "\
\"System Idle Process\",\"0\",\"Services\",\"0\",\"8 K\"\r
\"System\",\"4\",\"Services\",\"0\",\"20,528 K\"\r
\"chrome.exe\",\"1234\",\"Console\",\"1\",\"150,000 K\"\r
";

    #[test]
    fn parses_processes_by_pid() {
        let procs = parse(SAMPLE);
        assert_eq!(procs.len(), 3);
        assert_eq!(procs[&0].name, "System Idle Process");
        assert_eq!(procs[&4].name, "System");
        assert_eq!(procs[&1234].name, "chrome.exe");
        assert_eq!(procs[&1234].path, None);
    }

    #[test]
    fn skips_malformed_lines() {
        assert!(parse_line("").is_none());
        assert!(
            parse_line("INFO: No tasks are running which match the specified criteria.").is_none()
        );
        assert!(parse_line("\"chrome.exe\",\"not-a-pid\",\"Console\",\"1\",\"1 K\"").is_none());
        assert!(parse_line("\"chrome.exe\"").is_none());
    }
}

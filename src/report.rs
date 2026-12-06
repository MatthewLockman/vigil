//! The connection report: collect, join and write.

use std::io::Write;

use crate::collect::Collector;
use crate::error::Result;
use crate::output;

/// Collects connections and processes from `collector`, writes any skipped
/// lines to `warnings`, then writes one table row per connection to `out`.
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
pub(crate) fn report<C: Collector>(
    collector: &C,
    out: &mut impl Write,
    warnings: &mut impl Write,
) -> Result<()> {
    let (connections, mut skipped) = collector.connections()?;
    let (processes, skipped_processes) = collector.processes()?;
    skipped.extend(skipped_processes);

    output::write_warnings(warnings, &skipped)?;
    output::write_connections(out, &connections, &processes)?;
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::collect::fake::FakeCollector;

    /// Runs the report against `collector` and returns (stdout, stderr) as text.
    fn run_report<C: Collector>(collector: &C) -> (String, String) {
        let mut out = Vec::new();
        let mut warnings = Vec::new();
        report(collector, &mut out, &mut warnings).unwrap();
        (
            String::from_utf8(out).unwrap(),
            String::from_utf8(warnings).unwrap(),
        )
    }

    #[test]
    fn writes_header_and_one_row_per_connection() {
        let (out, warnings) = run_report(&FakeCollector::sample());
        let lines: Vec<&str> = out.lines().collect();

        assert_eq!(lines.len(), 1 + 4);
        assert!(lines[0].starts_with("PROTO"));
        assert!(warnings.is_empty());
    }

    #[test]
    fn joins_each_connection_to_its_process() {
        let (out, _) = run_report(&FakeCollector::sample());
        let lines: Vec<&str> = out.lines().collect();

        assert!(lines[1].contains("LISTEN") && lines[1].ends_with("svchost.exe"));
        assert!(lines[2].contains("ESTABLISHED") && lines[2].ends_with("chrome.exe"));
        assert!(lines[3].starts_with("UDP") && lines[3].ends_with("chrome.exe"));
        assert!(lines[4].ends_with("<unknown>"));
    }

    #[test]
    fn empty_collector_writes_only_the_header() {
        let empty = FakeCollector {
            connections: Vec::new(),
            processes: Default::default(),
        };
        let (out, _) = run_report(&empty);
        assert_eq!(out.lines().count(), 1);
    }
}

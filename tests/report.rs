//! Integration test: runs the full report through vigil's public API, the way
//! another crate would, with a `FakeCollector` so the result doesn't depend on
//! what's running on the machine.

use vigil::{Config, FakeCollector, Protocol, ReportOptions, SortKey, report};

/// Runs the report with `options` and returns what it wrote to (stdout, stderr).
fn run_with(collector: &FakeCollector, options: &ReportOptions) -> (String, String) {
    let mut out = Vec::new();
    let mut warnings = Vec::new();
    report(collector, options, &mut out, &mut warnings).expect("report should succeed");
    (
        String::from_utf8(out).expect("report output is UTF-8"),
        String::from_utf8(warnings).expect("warnings are UTF-8"),
    )
}

/// Builds the options `vigil` would use for these command-line arguments.
fn options_for(args: &[&str]) -> ReportOptions {
    let argv = std::iter::once("vigil").chain(args.iter().copied());
    Config::build(argv.map(String::from))
        .expect("valid arguments")
        .options
}

#[test]
fn full_report_against_fake_collector() {
    let (out, warnings) = run_with(&FakeCollector::sample(), &ReportOptions::default());

    let expected = "\
PROTO  LOCAL             REMOTE            STATE          PID  PROCESS
TCP    0.0.0.0:135       0.0.0.0:0         LISTEN        1368  svchost.exe
TCP    192.0.2.10:50000  203.0.113.46:443  ESTABLISHED   1234  chrome.exe
UDP    0.0.0.0:55336     203.0.113.46:443                1234  chrome.exe
UDP    0.0.0.0:123       *:*                            99999  <unknown>
";
    assert_eq!(out, expected);
    assert!(warnings.is_empty(), "unexpected warnings: {warnings}");
}

#[test]
fn command_line_filters_and_sort_flow_through_to_the_report() {
    let options = options_for(&["--proto", "tcp", "--sort", "pid"]);
    assert_eq!(options.protocol, Some(Protocol::Tcp));
    assert_eq!(options.sort, Some(SortKey::Pid));

    let (out, _) = run_with(&FakeCollector::sample(), &options);
    let pids: Vec<&str> = out
        .lines()
        .skip(1)
        .map(|line| line.split_whitespace().nth(4).expect("PID column"))
        .collect();
    assert_eq!(pids, ["1234", "1368"]);
}

#[test]
fn summary_from_the_command_line() {
    let (out, _) = run_with(&FakeCollector::sample(), &options_for(&["--summary"]));
    let expected = "\
CONNECTIONS      PID  PROCESS
          2     1234  chrome.exe
          1     1368  svchost.exe
          1    99999  <unknown>
";
    assert_eq!(out, expected);
}

#[test]
fn empty_collector_prints_only_the_header() {
    let (out, warnings) = run_with(&FakeCollector::empty(), &ReportOptions::default());
    assert_eq!(out.lines().count(), 1);
    assert!(out.starts_with("PROTO"));
    assert!(warnings.is_empty());
}

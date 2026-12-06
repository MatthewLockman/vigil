//! Integration test: runs the full report through vigil's public API, the way
//! another crate would, with a `FakeCollector` so the result doesn't depend on
//! what's running on the machine.

use vigil::{FakeCollector, report};

/// Runs the report and returns what it wrote to (stdout, stderr).
fn run(collector: &FakeCollector) -> (String, String) {
    let mut out = Vec::new();
    let mut warnings = Vec::new();
    report(collector, &mut out, &mut warnings).expect("report should succeed");
    (
        String::from_utf8(out).expect("report output is UTF-8"),
        String::from_utf8(warnings).expect("warnings are UTF-8"),
    )
}

#[test]
fn full_report_against_fake_collector() {
    let (out, warnings) = run(&FakeCollector::sample());

    let expected = "\
PROTO LOCAL                    REMOTE                   STATE           PID  PROCESS
TCP   0.0.0.0:135              0.0.0.0:0                LISTEN         1368  svchost.exe
TCP   192.0.2.10:50000         203.0.113.46:443         ESTABLISHED    1234  chrome.exe
UDP   0.0.0.0:55336            203.0.113.46:443                        1234  chrome.exe
UDP   0.0.0.0:123              *:*                                    99999  <unknown>
";
    assert_eq!(out, expected);
    assert!(warnings.is_empty(), "unexpected warnings: {warnings}");
}

#[test]
fn empty_collector_prints_only_the_header() {
    let (out, warnings) = run(&FakeCollector::empty());
    assert_eq!(out.lines().count(), 1);
    assert!(out.starts_with("PROTO"));
    assert!(warnings.is_empty());
}

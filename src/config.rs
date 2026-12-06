//! Command-line configuration: what vigil should do and how to filter,
//! sort and summarize the report.

use crate::error::{Result, VigilError};
use crate::model::Protocol;

/// What `vigil` was asked to do, parsed from the command line.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Config {
    pub action: Action,
    pub options: ReportOptions,
}

/// The one thing a run does.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Action {
    /// Print the connection report (the default).
    Report,
    Help,
    Version,
}

/// How to filter, order and present the connection report.
///
/// `Default` is the unfiltered, unsorted table: every connection in the order
/// the collector returned them.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct ReportOptions {
    /// `--pid <n>`: only connections owned by this process.
    pub pid: Option<u32>,
    /// `--proto tcp|udp`: only this protocol.
    pub protocol: Option<Protocol>,
    /// `--sort pid|process|remote`: the order of table rows.
    pub sort: Option<SortKey>,
    /// `--summary`: print connection counts per process instead of the table.
    pub summary: bool,
}

/// A column the table can be sorted by.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SortKey {
    Pid,
    Process,
    Remote,
}

impl Config {
    /// Builds a `Config` from command-line arguments, program name first
    /// (pass `std::env::args()`).
    ///
    /// Takes any iterator of `String`s rather than a slice, so it can take
    /// ownership of each argument as it goes and tests can pass a plain array.
    /// `--help` or `--version` anywhere wins over everything else.
    pub fn build(args: impl IntoIterator<Item = String>) -> Result<Config> {
        let mut args = args.into_iter().skip(1); // skip the program name
        let mut options = ReportOptions::default();

        while let Some(arg) = args.next() {
            match arg.as_str() {
                "-h" | "--help" => return Ok(Config::new(Action::Help)),
                "-V" | "--version" => return Ok(Config::new(Action::Version)),
                "--pid" => {
                    let value = next_value(&mut args, "--pid")?;
                    let pid = value.parse().map_err(|_| {
                        usage(format!("invalid --pid '{value}': expected a number"))
                    })?;
                    options.pid = Some(pid);
                }
                "--proto" => {
                    let value = next_value(&mut args, "--proto")?;
                    options.protocol = Some(match value.to_ascii_lowercase().as_str() {
                        "tcp" => Protocol::Tcp,
                        "udp" => Protocol::Udp,
                        _ => {
                            return Err(usage(format!(
                                "invalid --proto '{value}': expected tcp or udp"
                            )));
                        }
                    });
                }
                "--sort" => {
                    let value = next_value(&mut args, "--sort")?;
                    options.sort = Some(match value.to_ascii_lowercase().as_str() {
                        "pid" => SortKey::Pid,
                        "process" => SortKey::Process,
                        "remote" => SortKey::Remote,
                        _ => {
                            return Err(usage(format!(
                                "invalid --sort '{value}': expected pid, process or remote"
                            )));
                        }
                    });
                }
                "--summary" => options.summary = true,
                other => return Err(usage(format!("unknown argument '{other}'"))),
            }
        }

        Ok(Config {
            action: Action::Report,
            options,
        })
    }

    fn new(action: Action) -> Config {
        Config {
            action,
            options: ReportOptions::default(),
        }
    }
}

/// Takes the value that must follow `flag`, e.g. the `1234` in `--pid 1234`.
fn next_value(args: &mut impl Iterator<Item = String>, flag: &str) -> Result<String> {
    args.next()
        .ok_or_else(|| usage(format!("{flag} needs a value")))
}

fn usage(message: String) -> VigilError {
    VigilError::Usage(message)
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Builds a config from `vigil` followed by `args`.
    fn build(args: &[&str]) -> Result<Config> {
        let all = std::iter::once("vigil").chain(args.iter().copied());
        Config::build(all.map(String::from))
    }

    fn usage_message(args: &[&str]) -> String {
        match build(args) {
            Err(VigilError::Usage(message)) => message,
            other => panic!("expected a usage error for {args:?}, got {other:?}"),
        }
    }

    #[test]
    fn no_arguments_means_unfiltered_report() {
        let config = build(&[]).unwrap();
        assert_eq!(config.action, Action::Report);
        assert_eq!(config.options, ReportOptions::default());
    }

    #[test]
    fn help_and_version() {
        assert_eq!(build(&["--help"]).unwrap().action, Action::Help);
        assert_eq!(build(&["-h"]).unwrap().action, Action::Help);
        assert_eq!(build(&["--version"]).unwrap().action, Action::Version);
        assert_eq!(build(&["-V"]).unwrap().action, Action::Version);
        // Help wins even after other options or before invalid ones.
        assert_eq!(
            build(&["--pid", "4", "--help"]).unwrap().action,
            Action::Help
        );
        assert_eq!(build(&["--help", "--bogus"]).unwrap().action, Action::Help);
    }

    #[test]
    fn parses_every_report_option() {
        let config = build(&[
            "--pid",
            "1234",
            "--proto",
            "udp",
            "--sort",
            "remote",
            "--summary",
        ])
        .unwrap();
        assert_eq!(
            config.options,
            ReportOptions {
                pid: Some(1234),
                protocol: Some(Protocol::Udp),
                sort: Some(SortKey::Remote),
                summary: true,
            }
        );
    }

    #[test]
    fn values_are_case_insensitive() {
        let config = build(&["--proto", "TCP", "--sort", "Process"]).unwrap();
        assert_eq!(config.options.protocol, Some(Protocol::Tcp));
        assert_eq!(config.options.sort, Some(SortKey::Process));
    }

    #[test]
    fn rejects_bad_arguments_with_a_clear_message() {
        assert_eq!(usage_message(&["--bogus"]), "unknown argument '--bogus'");
        assert_eq!(usage_message(&["--pid"]), "--pid needs a value");
        assert_eq!(
            usage_message(&["--pid", "abc"]),
            "invalid --pid 'abc': expected a number"
        );
        assert_eq!(
            usage_message(&["--proto", "icmp"]),
            "invalid --proto 'icmp': expected tcp or udp"
        );
        assert_eq!(
            usage_message(&["--sort", "state"]),
            "invalid --sort 'state': expected pid, process or remote"
        );
    }
}

//! vigil: shows which processes on this machine are talking to the network.
//!
//! `main.rs` builds a [`Config`] from the command line and passes it to [`run`].

// Library code returns errors instead of panicking. Tests may still unwrap.
#![cfg_attr(not(test), deny(clippy::unwrap_used, clippy::expect_used))]

mod collect;
mod config;
mod error;
mod model;
mod output;
mod report;

use std::io;

pub use collect::{Collector, FakeCollector, NetstatCollector};
pub use config::{Action, Config, ReportOptions, SortKey};
pub use error::{Result, VigilError};
pub use model::{Connection, Process, Protocol, TcpState};
pub use report::report;

/// Does what `config` asks: prints help, the version, or the connection report.
///
/// For the report, lines that couldn't be parsed are written to stderr as
/// warnings and skipped. Fails if `netstat` or `tasklist` can't be run, or if
/// writing the output fails.
pub fn run(config: Config) -> Result<()> {
    match config.action {
        Action::Help => output::print_help(),
        Action::Version => output::print_version(),
        Action::Report => report(
            &NetstatCollector,
            &config.options,
            &mut io::stdout().lock(),
            &mut io::stderr().lock(),
        )?,
    }
    Ok(())
}

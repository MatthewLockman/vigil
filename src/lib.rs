//! vigil: shows which processes on this machine are talking to the network.
//!
//! `main.rs` parses arguments and calls into this library.

// Library code returns errors instead of panicking. Tests may still unwrap.
#![cfg_attr(not(test), deny(clippy::unwrap_used, clippy::expect_used))]

mod collect;
mod error;
mod model;
pub mod output;

pub use error::{Result, VigilError};

/// Collects every connection and process, then prints one line per connection.
///
/// Output lines that couldn't be parsed are reported on stderr as warnings
/// and skipped. Fails if `netstat` or `tasklist` can't be run.
pub fn run() -> Result<()> {
    let (connections, mut skipped) = collect::connections()?;
    let (processes, skipped_processes) = collect::processes()?;
    skipped.extend(skipped_processes);

    output::print_warnings(&skipped);
    output::print_connections(&connections, &processes);
    Ok(())
}

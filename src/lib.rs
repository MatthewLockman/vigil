//! vigil: shows which processes on this machine are talking to the network.
//!
//! `main.rs` parses arguments and calls into this library.

mod collect;
mod model;
pub mod output;

use std::io;

/// Collects every connection and process, then prints one line per connection.
///
/// Fails if `netstat` or `tasklist` can't be run.
pub fn run() -> io::Result<()> {
    let connections = collect::connections()?;
    let processes = collect::processes()?;
    output::print_connections(&connections, &processes);
    Ok(())
}

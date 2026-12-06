//! Everything vigil prints to the terminal.

/// The version from Cargo.toml, baked in at compile time.
const VERSION: &str = env!("CARGO_PKG_VERSION");

/// Prints the banner shown when vigil runs with no arguments.
pub fn print_banner() {
    println!("vigil {VERSION}");
    println!("Watches which processes on this machine talk to the network.");
    println!("Run `vigil --help` for usage.");
}

/// Prints `vigil <version>`.
pub fn print_version() {
    println!("vigil {VERSION}");
}

/// Prints usage and options.
pub fn print_help() {
    println!(
        "vigil {VERSION}
Shows which processes on this machine have network connections.

Usage: vigil [OPTIONS]

Options:
-h, --help       Print this help
-V, --version    Print the version"
    );
}

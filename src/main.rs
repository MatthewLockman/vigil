//! vigil: shows which processes on this machine are talking to the network.

use std::env;
use std::process;

/// The version from Cargo.toml, baked in at compile time.
const VERSION: &str = env!("CARGO_PKG_VERSION");

fn main() {
    let args: Vec<String> = env::args().collect();

    match args.get(1).map(String::as_str) {
        None => {
            print_banner();
            println!("Run `vigil --help` for usage.");
        }
        Some("--version" | "-V") => println!("vigil {VERSION}"),
        Some("--help" | "-h") => print_help(),
        Some(other) => {
            eprintln!("error: unknown argument '{other}'");
            eprintln!("Run `vigil --help` for usage.");
            process::exit(1);
        }
    }
}

fn print_banner() {
    println!("vigil {VERSION}");
    println!("Watches which processes on this machine talk to the network.");
}

fn print_help() {
    println!(
        "vigil {VERSION}
Shows which processes on this machine have network connections.

Usage: vigil [OPTIONS]

Options:
-h, --help       Print this help
-V, --version    Print the version"
    );
}

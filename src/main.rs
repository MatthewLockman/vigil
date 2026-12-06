//! vigil command-line entry point: parses arguments and calls into the library.

use std::env;
use std::process;

use vigil::output;

fn main() {
    let args: Vec<String> = env::args().collect();

    match args.get(1).map(String::as_str) {
        None => {
            if let Err(err) = vigil::run() {
                eprintln!("error: {err}");
                process::exit(1);
            }
        }
        Some("--version" | "-V") => output::print_version(),
        Some("--help" | "-h") => output::print_help(),
        Some(other) => {
            eprintln!("error: unknown argument '{other}'");
            eprintln!("Run `vigil --help` for usage.");
            process::exit(1);
        }
    }
}

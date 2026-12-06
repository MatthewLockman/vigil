//! vigil command-line entry point: builds a `Config` from the arguments and
//! runs it.

use std::env;
use std::process;

use vigil::Config;

fn main() {
    let config = Config::build(env::args()).unwrap_or_else(|err| {
        eprintln!("error: {err}");
        eprintln!("Run `vigil --help` for usage.");
        process::exit(1);
    });

    if let Err(err) = vigil::run(config) {
        eprintln!("error: {err}");
        process::exit(1);
    }
}

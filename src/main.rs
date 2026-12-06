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

/// Returns the file name at the end of a Windows or Unix path.
///
/// `C:\Windows\System32\svchost.exe` becomes `svchost.exe`.
///
/// Borrows: we only need to read the path, and the result is a slice that
/// points into the caller's string, so no new memory is allocated. Because the
/// returned `&str` borrows from `path`, the compiler won't let it outlive the
/// string it came from.
#[allow(dead_code)] // Used once the netstat/tasklist parser lands (#7).
fn shorten_path(path: &str) -> &str {
    // Both separators are one byte (ASCII), so `i + 1` is always a valid
    // char boundary and the slice can't panic.
    match path.rfind(['\\', '/']) {
        Some(i) => &path[i + 1..],
        None => path,
    }
}

/// Formats an IP address and port as `ip:port`, putting IPv6 addresses in
/// brackets (`[::1]:443`) so the port's colon isn't confused with the address.
///
/// Borrows `ip` because we only read it. `port` is a `u16`, which is `Copy`,
/// so passing it by value just copies two bytes. Returns an owned `String`
/// because the result is new text that didn't exist in either input.
#[allow(dead_code)] // Used once the netstat/tasklist parser lands (#7).
fn format_endpoint(ip: &str, port: u16) -> String {
    if ip.contains(':') {
        format!("[{ip}]:{port}")
    } else {
        format!("{ip}:{port}")
    }
}

/// Removes a trailing `.exe` (any case) from a process name:
/// `chrome.exe` becomes `chrome`.
///
/// Takes ownership on purpose: the caller hands over a `String` it no longer
/// needs (for example, a name it just parsed out of `tasklist`), and we
/// shorten that same buffer in place with `truncate`. Then we hand it back.
/// Borrowing (`&str`) would force us to allocate a new `String` for the result.
/// Borrowing mutably (`&mut String`) would work too, but taking and returning
/// ownership lets callers chain it: `let name = strip_exe_suffix(raw);`.
#[allow(dead_code)] // Used once the netstat/tasklist parser lands (#7).
fn strip_exe_suffix(mut name: String) -> String {
    // `checked_sub` avoids underflow on names shorter than 4 bytes, and `get`
    // returns `None` instead of panicking if the cut lands inside a multi-byte
    // character.
    let has_exe = name
        .len()
        .checked_sub(4)
        .and_then(|start| name.get(start..))
        .is_some_and(|tail| tail.eq_ignore_ascii_case(".exe"));

    if has_exe {
        name.truncate(name.len() - 4);
    }
    name
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn shorten_path_windows() {
        assert_eq!(
            shorten_path(r"C:\Windows\System32\svchost.exe"),
            "svchost.exe"
        );
    }

    #[test]
    fn shorten_path_forward_slashes() {
        assert_eq!(shorten_path("C:/Program Files/app.exe"), "app.exe");
    }

    #[test]
    fn shorten_path_no_separator() {
        assert_eq!(shorten_path("System"), "System");
    }

    #[test]
    fn shorten_path_trailing_separator_is_empty() {
        assert_eq!(shorten_path(r"C:\Windows\"), "");
    }

    #[test]
    fn shorten_path_returns_slice_of_input() {
        let path = String::from(r"C:\tools\vigil.exe");
        let name = shorten_path(&path);
        // Same bytes in memory: proof that nothing was copied.
        let offset = name.as_ptr() as usize - path.as_ptr() as usize;
        assert_eq!(&path[offset..], name);
    }

    #[test]
    fn format_endpoint_ipv4() {
        assert_eq!(format_endpoint("192.168.1.10", 443), "192.168.1.10:443");
    }

    #[test]
    fn format_endpoint_ipv6() {
        assert_eq!(format_endpoint("::1", 8080), "[::1]:8080");
        assert_eq!(format_endpoint("fe80::1", 0), "[fe80::1]:0");
    }

    #[test]
    fn strip_exe_suffix_removes_any_case() {
        assert_eq!(strip_exe_suffix(String::from("chrome.exe")), "chrome");
        assert_eq!(strip_exe_suffix(String::from("SVCHOST.EXE")), "SVCHOST");
    }

    #[test]
    fn strip_exe_suffix_leaves_other_names() {
        assert_eq!(strip_exe_suffix(String::from("System")), "System");
        assert_eq!(strip_exe_suffix(String::from("exe")), "exe");
        assert_eq!(strip_exe_suffix(String::from("")), "");
        assert_eq!(strip_exe_suffix(String::from("日本.exe")), "日本");
        assert_eq!(strip_exe_suffix(String::from("日本語")), "日本語");
    }
}

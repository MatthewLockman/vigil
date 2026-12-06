//! Gathering processes and connections from the system.

/// Returns the file name at the end of a Windows or Unix path,
/// e.g. `C:\Windows\System32\svchost.exe` -> `svchost.exe`.
///
/// Borrows `path` and returns a slice of it, so nothing is allocated.
#[allow(dead_code)] // Used by the netstat/tasklist parser (#7).
fn shorten_path(path: &str) -> &str {
    // Separators are single-byte ASCII, so `i + 1` is always a char boundary.
    match path.rfind(['\\', '/']) {
        Some(i) => &path[i + 1..],
        None => path,
    }
}

/// Removes a trailing `.exe` (any case) from a process name,
/// e.g. `chrome.exe` -> `chrome`.
///
/// Takes ownership so the buffer can be truncated in place without allocating.
#[allow(dead_code)] // Used by the netstat/tasklist parser (#7).
fn strip_exe_suffix(mut name: String) -> String {
    // `checked_sub` guards short names; `get` returns `None` on a non-char boundary.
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
        // `name` points into `path`'s buffer, so nothing was copied.
        let offset = name.as_ptr() as usize - path.as_ptr() as usize;
        assert_eq!(&path[offset..], name);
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

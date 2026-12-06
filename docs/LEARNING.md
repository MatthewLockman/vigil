# Learning log

## Phase 0 retro: Rust fundamentals

Date: 2026-12-06

Phase 0 took Vigil from an empty `cargo new` to a working CLI that lists every
TCP/UDP connection on the machine with its owning process, with filters,
sorting and a per-process summary. Each issue followed a chapter of
[the Rust Book](https://doc.rust-lang.org/book/).

| Issue | Book | What I built | Concepts |
|---|---|---|---|
| #3 | ch. 1–3 | Banner, `--version`, `--help` | `cargo`, `std::env::args`, `match` |
| #4 | ch. 4 | `shorten_path`, `strip_exe_suffix` | Ownership, borrowing, returning slices, taking `String` by value |
| #5 | ch. 5–6 | `Process`, `Connection`, `Protocol`, `TcpState` | Structs, enums, `Option` instead of placeholders, `Display` |
| #6 | ch. 7 | `lib.rs` + `model` / `collect` / `output` | Packages vs crates, modules, `pub` vs `pub(crate)`, private fields enforcing rules |
| #7 | ch. 8 | netstat/tasklist parsers, join by PID | `Vec`, `String` vs `&str`, `HashMap`, slice patterns, submodules |
| #8 | ch. 9 | `VigilError`, warnings for malformed lines | `Result`, `?`, `From`, `std::error::Error`, no `unwrap` in library code |
| #9 | ch. 10 | `Collector` trait, `NetstatCollector`, `FakeCollector` | Traits, generics vs `dyn`, explicit lifetimes (`Record<'a>`) |
| #10 | ch. 11 | Sanitized fixtures, integration test | Unit vs integration tests, `include_str!`, public API for `tests/` |
| #11 | ch. 12 | `Config::build`, `run(config)`, `--pid` / `--proto` | minigrep's structure, iterator-based arg parsing, usage errors |
| #12 | ch. 13 | `--sort`, `--summary`, aligned table | Closures, `filter` / `map` / `fold`, `sort_by_key` / `sort_by`, `Iterator::cmp` |

Decisions recorded along the way: [ADR 0004](decisions/0004-ship-fakecollector-in-public-api.md)
and [ADR 0005](decisions/0005-public-model-types-with-crate-private-fields.md).

### What clicked

- **Ownership and borrowing.** When to borrow (`&str`) and when to take
  ownership (`String`) now feels natural, e.g. returning a slice of the input
  in `shorten_path` versus owning the name in `Process`.
- **Structs, enums and `Option`.** Modelling "UDP has no state" as `None`
  instead of a placeholder, and letting `match` force me to handle every case.
- **Errors with `Result` and `?`.** A single `VigilError` with `From<io::Error>`
  makes `?` do the plumbing, and banning `unwrap()` in library code keeps
  failures explicit.
- **Iterators and closures.** `filter` / `map` / `fold` / `collect` read better
  than index loops, and `sort_by_key` keeps sorting to one line.

### What didn't (yet)

- **Lifetimes.** I follow `Record<'a>` and `Row<'a>` when I read them, but I
  wouldn't yet know when to add one myself, or why `process_name` returns
  `&'a str` instead of a borrow of `self`. To re-read:
  [ch. 10.3](https://doc.rust-lang.org/book/ch10-03-lifetime-syntax.html).
- **Traits: generics vs `dyn`.** I understand that `Collector` is a contract,
  but the trade-off between monomorphization and vtables still feels abstract.
  To re-read: [ch. 10.2](https://doc.rust-lang.org/book/ch10-02-traits.html)
  and [ch. 18.2](https://doc.rust-lang.org/book/ch18-02-trait-objects.html).

### How I worked

Claude wrote each issue's code and explained it, especially ownership,
borrowing, lifetimes and error handling, and I reviewed every change before
committing. That worked well, and I'm keeping the same approach for Phase 1.

### Going into Phase 1

Phase 1 replaces `netstat`/`tasklist` with native Win32 APIs through the
`windows` crate (#13 onward). What I want to focus on:

- **Understanding `unsafe`:** what it actually allows, and how to keep each
  `unsafe` block small, justified and wrapped in a safe API.
- **FFI and Win32 types:** raw pointers, buffers, handles and `HRESULT`s, and
  converting them into Vigil's own types.
- **Security mindset:** `WinVerifyTrust` and flagging unsigned binaries (#18),
  and parsing OS data defensively.
- **Shipping and CI:** release builds, signing, SBOM and provenance (#30–#37).

Lifetimes and trait objects will come up again with FFI and the background
monitor (#23), which makes them a good thing to revisit early.

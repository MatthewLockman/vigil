# 0002. Crate choices for Windows APIs and the CLI

Date: 2026-12-15
Status: Proposed

Milestone 1 replaces the `netstat` / `tasklist` parsers with native Windows
APIs and moves the CLI onto standard crates. Phase 0 had no dependencies, so
every crate here is a new trust and maintenance decision. This ADR records one
section per choice. Each section covers maintenance, license (must pass
`deny.toml`, which allows MIT and Apache-2.0) and binary size.

## 1. `windows` vs `windows-sys` for Win32 calls

### Context

Milestone 1 needs these Win32 APIs:

| Issue | API | Cargo feature |
|---|---|---|
| #14 | `CreateToolhelp32Snapshot`, `OpenProcess`, `QueryFullProcessImageNameW` | `Win32_System_Diagnostics_ToolHelp`, `Win32_System_Threading` |
| #15, #16 | `GetExtendedTcpTable`, `GetExtendedUdpTable` | `Win32_NetworkManagement_IpHelper` |
| #18 | `WinVerifyTrust` | `Win32_Security_WinTrust` |

Microsoft publishes two crates from the same repo
([microsoft/windows-rs](https://github.com/microsoft/windows-rs)), with the
same version number (0.101 today) and the same features, one per API
namespace:

- **`windows-sys`**: raw function declarations, constants and ABI types.
  Every call is `unsafe`, returns the native value (`BOOL`, `u32` status,
  raw handle), and the caller reads `GetLastError` and frees resources by
  hand.
- **`windows`**: the same APIs projected into more Rust-like signatures.
  Where the metadata allows it, `BOOL` and `HRESULT` returns become
  `windows::core::Result<T>` (so `?` works), out-parameters become return
  values, pointer/length pairs become slices, and handles are typed. It also
  covers COM and WinRT, which `windows-sys` does not. Calls into Win32 are
  still `unsafe`.

### Options

| | `windows` | `windows-sys` |
|---|---|---|
| Maintenance | Microsoft, same release train | Microsoft, same release train |
| License | MIT OR Apache-2.0 | MIT OR Apache-2.0 |
| Download size (0.101) | ~9.5 MB | ~2.5 MB |
| Compile time | Slower (more generated code per feature) | Faster |
| Binary size | Only called functions are linked; difference is small | Smallest |
| Error handling | `Result<T>` and `?` for many calls | Manual status and `GetLastError` checks |
| COM / WinRT | Yes | No |
| MSRV | 1.85 | 1.85 |

### Decision (proposed)

Use **`windows`**, with only the features listed above enabled.

- ADR 0001 already chose it, and nothing in Milestone 1 argues against that.
- `Result<T>` fits the `VigilError` design from #8: a Win32 failure can
  convert with `From<windows::core::Error>` and flow through `?`, the same
  way `io::Error` does today.
- Fewer hand-written status checks means fewer places to get an `unsafe`
  call wrong, which matters more than compile time for a security tool.
- Not every call is projected. `GetExtendedTcpTable` still returns a `u32`
  status and fills a caller-sized buffer, so #15 will need a small
  hand-written check either way.

Rules that apply whichever crate we use:

- Keep every `unsafe` block inside one module per API (for example
  `collect/windows/tcp.rs`), behind a safe function that returns Vigil's own
  types.
- Write a `// SAFETY:` comment above each `unsafe` block that says which
  invariant the caller is upholding.
- Close every handle from `OpenProcess` / `CreateToolhelp32Snapshot`, ideally
  through a small guard type with `Drop`.

### Consequences

- First real dependency, so #48 (tighten `deny.toml`) should land first.
- Version bumps are 0.x and often breaking. Dependabot will open a PR for
  each; review them like code changes.
- Revisit if build times hurt, or if we end up using almost no projected
  signatures. Switching to `windows-sys` is mechanical because the paths and
  features are the same.

## 2. `sysinfo` vs Toolhelp32 for processes

_To do in a later session._

## 3. `clap` for argument parsing

_To do in a later session._

## 4. `serde` / `serde_json` for `--json`

_To do in a later session._

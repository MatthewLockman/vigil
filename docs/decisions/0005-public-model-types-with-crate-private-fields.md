# 0005. Public model types with crate-private fields

Date: 2026-12-06
Status: Accepted

## Context

Issue #10 made `Collector`, `report` and `FakeCollector` public so an
integration test can use them. `Collector`'s methods return `Connection` and
`Process`, and a public trait can't mention types that outside code can't
name (Rust's `private_interfaces` lint), so the model types had to become
`pub` as well.

That raised the question of how much of each type to expose:

1. Make the types `pub` but keep their fields `pub(crate)` and the
   `Connection` constructors crate-only.
2. Make the fields `pub` (or add public getters and constructors) now.

`Connection` has a rule to protect: a TCP entry always has a state and a
remote, and a UDP entry never has a state. Private fields plus
`Connection::tcp` / `Connection::udp` are what enforce that rule.

## Decision

Re-export `Connection`, `Process`, `Protocol` and `TcpState` as `pub`, but
keep every field `pub(crate)` and the `Connection` constructors and getters
crate-only.

## Consequences

- Outside code can receive and pass around model values but can't build or
  change them, so the TCP/UDP rule can't be broken from outside the crate.
- The public API stays as small as the current consumers need: nothing
  outside the crate reads a field yet.
- Outside code can't read data such as `process.name` yet. The first consumer
  that needs to, likely the tray app (#25) or `--json` output (#20), will add
  public getters for exactly the fields it uses.
- Widening visibility later is backwards compatible. Narrowing it would not
  be, which is why I'm starting narrow.

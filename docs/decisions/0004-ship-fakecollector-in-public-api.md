# 0004. Ship FakeCollector in the public API

Date: 2026-12-06
Status: Accepted

## Context

Issue #10 adds an integration test in `tests/` that runs the full report
against `FakeCollector`, a `Collector` that returns fixed data. Integration
tests compile as a separate crate that links the normal (non-test) build of
the library. That means they can only use items that are `pub`, and anything
marked `#[cfg(test)]` doesn't exist for them.

Until now `FakeCollector` was `#[cfg(test)]` and crate-private. I considered
two ways to make it reachable:

1. Make it a normal `pub` item, re-exported from `lib.rs`.
2. Put it behind a Cargo feature (e.g. `test-support`) that integration tests
   enable, so it's left out of normal builds.

## Decision

Make `FakeCollector` a normal public item (`vigil::FakeCollector`), with
private fields and `FakeCollector::sample()` / `FakeCollector::empty()` as
constructors.

## Consequences

- The integration test uses the library exactly as another crate would, with
  no extra Cargo configuration.
- `FakeCollector` is compiled into the release binary. It's a few hundred
  bytes of test data, so I'm accepting that.
- Test support code is part of the public API. That's fine while `main.rs` and
  the tests are the only consumers.
- Because it's no longer test-only, `FakeCollector` follows library rules:
  no `unwrap()`/`expect()` (it builds addresses from parts instead of parsing
  strings).
- I would revisit this and move it behind a `test-support` feature if Vigil is
  ever published as a library crate, or if the fake grows large.

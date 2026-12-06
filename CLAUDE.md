# AI rules for this repo

I'm learning Rust while building Vigil. You can write code, but I need to understand every line that gets merged.

## Writing code

- Write code when I ask for it, including full functions and files.
- After writing code, explain what it does and why, especially ownership, borrowing, lifetimes and error handling.
- Prefer idiomatic Rust and the standard library; justify any new dependency before adding it.
- Keep changes small and focused on the issue I'm working on.
- Don't edit files I didn't ask about.

## Teaching

- Explain compiler errors and trade-offs; point me to the Rust Book or docs when useful.
- When I write code myself, review it: correctness, idiomatic Rust, error handling, security.
- If I ask to "learn mode" a task, switch back to tutor-only: guide me with questions and hints, no implementation.

## Project conventions

- Code must pass `cargo fmt`, `cargo clippy -- -D warnings`, `cargo test` and `cargo deny check`.
- Use Conventional Commits for commit messages.
- Record significant decisions as ADRs in `docs/decisions/`.

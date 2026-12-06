# 0001. Use Rust for Vigil

Date: 2026-12-05
Status: Accepted

## Context

I want a personal project that teaches me a new language while staying close to
my security work. I considered three options: a game (new engine and language), a
SaaS app with a full DevSecOps pipeline, and a native Windows app. The SaaS path
overlaps heavily with my day job (Terraform, policy-as-code, cloud pipelines), and
a game would mean learning an engine, art and design on top of a language.

Vigil is a Windows tray app that monitors processes and network connections and
flags unsigned binaries. It needs direct access to Win32 APIs (process enumeration,
`GetExtendedTcpTable`, `WinVerifyTrust`), should ship as a small self-contained
binary, and has to be buildable in limited evenings alongside my master's and
certifications.

## Decision

Build Vigil in Rust, using Microsoft's `windows` crate for Win32 access and the
stable MSVC toolchain.

## Consequences

- Memory safety by default. For a security tool that parses OS data, this removes
  a whole class of bugs, and memory-safe languages are a growing AppSec priority
  I want hands-on experience with.
- First-class Windows bindings and a single native `.exe` with no runtime to
  install.
- The borrow checker has a real learning curve. Early progress will be slower than
  in a language I already know; I am accepting that because learning is the goal.
- I am committed to Windows as the primary target and to the Rust toolchain
  (rustup, MSVC build tools, cargo-based CI).
- I would revisit this if Windows API coverage in Rust blocks a core feature, or if
  the learning curve stalls the project for more than a few weeks.

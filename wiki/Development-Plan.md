# SigmaOS-job-control — Development Plan

> **Last Updated:** 2027-01-02 · **Domain:** CLI Utilities, Coreutils, Developer Tools & Libraries · **Maturity:** `Beta`

## 1. Current State & Contract

- **Description:** POSIX job-control table: foreground/background/stopped jobs, terminal fg pgid, SIGTSTP/SIGTTIN/SIGTTOU/SIGCONT routing decisions
- **Language / Scope:** `Rust` (3 source files, 961 non-empty LOC, 1 test files)
- **Provides:** `job-table`, `job-control-model`, `signal-routing`
- **Depends On:** None declared
- **Test Evidence:** 20 tests green; CLI e2e verified (demo lifecycle walkthrough)

## 2. Open-Source OS Parity Benchmarks

External distributions are referenced strictly as engineering benchmarks; shipped `SigmaOS-job-control` code and docs remain 100% SigmaOS-branded (`GPL-3.0-or-later`).

- **Fleet Domain Benchmarks:** GNU/BSD coreutils, ripgrep/fd (zero-alloc streaming), git/Jujutsu, cargo-nextest, POSIX/SUSv4.
- **Debian / Stable Baseline:** Debian `coreutils` / `util-linux` / `debianutils` and GNU (`gitGNU`) `binutils`/`gcc`/`gdb`/`make`/`autotools` POSIX/SUSv4 flag, exit-code, and manpage discipline
- **Cross-Distro Inspiration:** Linux Mint clear human-readable diagnostics, `--help`/`--json` consistency, and safe defaults
- **Domain Engineering Rule:** Stream large inputs with bounded memory, decouple `lib.rs` from `main.rs`, and test invalid flags/pipes.

## 3. Phased Development Roadmap

### Phase 1 — Active Milestone
- waitpid status, orphaned-pgrp SIGHUP, terminal modes, change notification

### Phase 2 — Open-Source OS Parity & Hardening
- Ensure `tests/` CLI integration tests cover `--help`, invalid flags, and edge cases.
- Keep `README.md`, `STATUS.md`, and `wiki/` aligned with implemented flags only.

### Phase 3 — Fleet Integration & Release Readiness
- Keep `COMPONENT.toml` (`provides`/`depends_on`) and `tools-sigmaos.sh` synced with `SigmaOS/COMPONENTS.toml`.
- Maintain AAA + FIRST unit and `tests/` CLI integration tests (including deterministic failure-path tests).
- Sync `STATUS.md`, `CHANGELOG.md`, and `wiki/` to `origin/main` and `<repo>.wiki.git`.

## 4. Verification Gate

```sh
cargo fmt --all -- --check
cargo clippy --all-targets --all-features -- -D warnings
cargo build
cargo test
```

## 5. See Also

- [Home](Home.md)
- [README](../README.md) · [STATUS](../STATUS.md) · [COMPONENT.toml](../COMPONENT.toml)
- [Future Plan: Linux & BSD Parity](https://github.com/AaryanSinghChauhan09/SigmaOS/wiki/Future-Plan-Linux-and-BSD-Parity)
- [Competitor Parity & Gap Matrix](https://github.com/AaryanSinghChauhan09/SigmaOS/wiki/Competitor-Parity-And-Gap-Matrix)

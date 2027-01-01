# SigmaOS-job-control — Status

> **Last Inspected:** 2026-12-25 | **Component ID:** `sigmaos-job-control` | **License:** `GPL-3.0-or-later`

## 1. Current Working Status

- **Description:** POSIX job-control table — fg/bg/stopped jobs, terminal fg pgid, signal routing decisions
- **Working State**: Working — CLI verified end-to-end
- **Declared Maturity**: Beta
- **Test Evidence**: 20 tests green (fg promotion/demotion, stop fg clears terminal, bg stopped→SIGCONT, bg fg rejected, fg stopped→SIGCONT, tty write/read violations→SIGTTOU/SIGTTIN, table full/bad pgid/no-such-job errors, job numbering); e2e `demo` narrates full lifecycle incl. tty violation.
- **Next Milestone**: waitpid status integration, orphaned-pgrp SIGHUP, terminal mode tracking, job notification on state change
- **CI Workflows**: scaffold workflows present; candidate for `cargo test` matrix
- **Git State**: Local commit; GitHub repo creation pending (rate limit)

## 2. What's implemented

`jobs.rs` (`Job`/`JobState`/`JobTable`/`JobAction`/`Signal`; launch/put_in_foreground/put_in_background/stop/bg_tty_write/bg_tty_read/remove/jobs/foreground; 5-variant `JobError`) · CLI `demo`/`run` with script verbs.

## 3. Architecture

Single mechanism-only module over the fleet `ComponentLifecycle` scaffold; pure state machine, no unsafe, no syscalls.

## 4. Honest limits & scope split

Decision layer only — real signal delivery belongs to the shell/terminal runtime. Distinct from published `SigmaOS-shell` (the shell itself); this is the reusable job-table mechanism.

<!-- sigmaos-whats-next:begin -->

## What's next

- **Declared maturity:** `Beta`
- **Next milestone:** waitpid status, orphaned-pgrp SIGHUP, terminal modes, change notification
- **Test evidence:** 20 tests green; CLI e2e verified (demo lifecycle walkthrough)
- Declared next milestone: waitpid status, orphaned-pgrp SIGHUP, terminal modes, change notification
- Harden edge cases, extend differential tests against the reference behavior, and wire the component into the ISO image / dependent suites.
- Agent entry points: `AGENTS.md` (rules), `STATUS.md` (current state + fleet connections), `COMPONENT.toml` (contract), `wiki/` (full docs).

<!-- sigmaos-whats-next:end -->

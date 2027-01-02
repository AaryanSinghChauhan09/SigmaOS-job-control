# SigmaOS-job-control

POSIX job-control table: foreground/background/stopped jobs, terminal fg pgid, SIGTSTP/SIGTTIN/SIGTTOU/SIGCONT routing decisions

**Status:** Beta · stability `beta` · rust · GPL-3.0-or-later

## Component Contract

- **Provides:** `job-table`, `job-control-model`, `signal-routing`
- **Depends on:** none declared
- **Test evidence:** `20 tests green; CLI e2e verified (demo lifecycle walkthrough)`
- **Next milestone:** waitpid status, orphaned-pgrp SIGHUP, terminal modes, change notification

## Modules

- `jobs`

## Overview

POSIX job-control table model for SigmaOS shells — tracks process-group
jobs per controlling terminal and produces the signal/terminal
 decisions a shell would make.

- **Category:** System Services
- **Engine:** job-control
- **Tier:** 2
- **Language:** Rust
- **Provides:** job table, fg/bg/stop model, signal routing

## What it does

- **`JobTable`** — pgid-keyed job map with capacity limit; jobs carry
  command line + `Foreground`/`Background`/`Stopped` state.
- **Terminal fg pgid** — exactly one foreground process group per
  terminal (`tcsetpgrp` semantics); `None` = shell owns the terminal.
- **Operations → `JobAction` decisions**:
  - `put_in_foreground` — demotes current fg job, SIGCONTs stopped
    targets, updates fg pgid.
  - `put_in_background` — stopped → SIGCONT + background; foreground →
    `BadState` error.
  - `stop` — SIGTSTP; stopping the fg job clears terminal fg.
  - `bg_tty_write`/`bg_tty_read` — background tty violations produce
    SIGTTOU/SIGTTIN stops (foreground jobs unaffected).
  - `launch`/`remove`/`jobs` listing with `%n` job numbers.
- Typed `JobError` — `NoSuchJob`, `TableFull`, `BadPgid` (≤1 rejected),
  `BadState`.

## CLI

```sh
sigmaos-job-control demo           # scripted fg/bg/stop/tty walkthrough
sigmaos-job-control run script.txt # verbs: launch|fg|bg|stop|ttyw|ttyr|rm|jobs
```

## Honest limits

Decision model only — **no real `kill(2)`/`tcsetpgrp(2)`/signals**;
callers execute the returned `JobAction`s. No waitpid status tracking,
no terminal modes (icanon/echo), no orphaned-pgrp SIGHUP rules.

## Build & Test

```sh
cargo build
cargo test
cargo clippy --all-targets --all-features -- -D warnings
cargo fmt --all -- --check
```

Part of the [SigmaOS](https://github.com/AaryanSinghChauhan09/SigmaOS)
multi-repository component ecosystem.

## License

GPL-3.0-or-later — see [LICENSE](../LICENSE).

## See Also

- [SigmaOS](https://github.com/AaryanSinghChauhan09/SigmaOS) — fleet connector & registry
- [SigmaOS-meta](https://github.com/AaryanSinghChauhan09/SigmaOS-meta) — fleet status & agent guide
- [SigmaOS-ISO](https://github.com/AaryanSinghChauhan09/SigmaOS-ISO) — bootable images + installers

## Links

- [Repository](https://github.com/AaryanSinghChauhan09/SigmaOS-job-control)
- [README](../README.md) · [AGENTS](../AGENTS.md) · [COMPONENT.toml](../COMPONENT.toml)
- [SigmaOS Fleet Registry](https://github.com/AaryanSinghChauhan09/SigmaOS)
- [SigmaOS Documentation](https://github.com/AaryanSinghChauhan09/SigmaOS/wiki)

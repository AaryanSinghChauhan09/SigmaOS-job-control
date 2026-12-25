# SigmaOS-job-control

POSIX job-control table: foreground/background/stopped jobs, terminal fg pgid, SIGTSTP/SIGTTIN/SIGTTOU/SIGCONT routing decisions.

## Status & Architecture
- **Maturity:** `Beta`
- **Provides:** `job-table`, `job-control-model`, `signal-routing`
- **Depends On:** None declared
- **Test Evidence:** 20 tests green; CLI e2e verified (demo lifecycle walkthrough)
- **Source Modules:** `src/jobs.rs`, `src/lib.rs`, `src/main.rs`

## Verification
```sh
cargo fmt --check
cargo clippy --offline --all-targets -- -D warnings
cargo test --offline
```

#![forbid(unsafe_code)]

//! job-control — POSIX job-control table CLI.
//!
//! Commands:
//!   demo            scripted fg/bg/stop/tty-violation walkthrough
//!   run <script>    execute simple job commands from a file

use sigmaos_job_control_lib::jobs::{JobTable, Signal};
use std::process::ExitCode;

fn signal_name(s: Signal) -> &'static str {
    match s {
        Signal::SigCont => "SIGCONT",
        Signal::SigTstp => "SIGTSTP",
        Signal::SigTtou => "SIGTTOU",
        Signal::SigTtin => "SIGTTIN",
    }
}

fn describe(a: &sigmaos_job_control_lib::jobs::JobAction) -> String {
    let sig = a
        .signal
        .map(|s| format!(" signal={}", signal_name(s)))
        .unwrap_or_default();
    let fg = match a.new_foreground {
        Some(Some(p)) => format!(" fg_pgid={p}"),
        Some(None) => " fg_pgid=<shell>".to_string(),
        None => String::new(),
    };
    format!("{}{}{}", a.note, sig, fg)
}

fn apply(t: &mut JobTable, cmd: &str) -> Result<String, String> {
    let mut it = cmd.split_whitespace();
    let verb = it.next().ok_or("empty command")?;
    if verb == "jobs" {
        let rows: Vec<String> = t
            .jobs()
            .iter()
            .map(|(n, j)| format!("%{n} [{}] {} {}", j.state.as_str(), j.pgid, j.command))
            .collect();
        return Ok(if rows.is_empty() {
            "(no jobs)".into()
        } else {
            rows.join("\n")
        });
    }
    let pgid: i32 = it
        .next()
        .ok_or("missing pgid")?
        .parse()
        .map_err(|_| "bad pgid")?;
    match verb {
        "launch" => {
            let rest = it.collect::<Vec<_>>().join(" ");
            t.launch(pgid, if rest.is_empty() { "job" } else { &rest })
                .map_err(|e| e.to_string())?;
            Ok(format!("launched pgid {pgid}"))
        }
        "fg" => t
            .put_in_foreground(pgid)
            .map(|a| describe(&a))
            .map_err(|e| e.to_string()),
        "bg" => t
            .put_in_background(pgid)
            .map(|a| describe(&a))
            .map_err(|e| e.to_string()),
        "stop" => t
            .stop(pgid)
            .map(|a| describe(&a))
            .map_err(|e| e.to_string()),
        "ttyw" => t
            .bg_tty_write(pgid)
            .map(|a| describe(&a))
            .map_err(|e| e.to_string()),
        "ttyr" => t
            .bg_tty_read(pgid)
            .map(|a| describe(&a))
            .map_err(|e| e.to_string()),
        "rm" => t
            .remove(pgid)
            .map(|j| format!("removed pgid {}", j.pgid))
            .map_err(|e| e.to_string()),
        _ => Err(format!("unknown verb {verb}")),
    }
}

fn main() -> ExitCode {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let Some(cmd) = args.first().map(String::as_str) else {
        eprintln!("usage: job-control demo | run <script>");
        return ExitCode::from(2);
    };
    let mut t = JobTable::new(16);
    let script: Vec<String> = match cmd {
        "demo" => vec![
            "launch 100 vim file".into(),
            "launch 200 gcc main.c".into(),
            "launch 300 tail -f log".into(),
            "fg 100".into(),
            "stop 100".into(), // ^Z on fg job
            "bg 100".into(),   // resume in bg
            "fg 200".into(),
            "ttyw 100".into(), // bg job writes tty -> SIGTTOU
            "jobs".into(),
            "fg 100".into(), // stopped -> SIGCONT + fg
            "rm 300".into(),
            "jobs".into(),
        ],
        "run" => {
            let Some(path) = args.get(1) else {
                eprintln!("usage: job-control run <script>");
                return ExitCode::from(2);
            };
            match std::fs::read_to_string(path) {
                Ok(s) => s.lines().map(str::to_string).collect(),
                Err(e) => {
                    eprintln!("error: {path}: {e}");
                    return ExitCode::FAILURE;
                }
            }
        }
        _ => {
            eprintln!("unknown command: {cmd}");
            return ExitCode::from(2);
        }
    };
    let mut failed = false;
    for line in script {
        let line = line.trim();
        if line.is_empty() || line.starts_with('#') {
            continue;
        }
        match apply(&mut t, line) {
            Ok(out) => println!("$ {line}\n  {out}"),
            Err(e) => {
                println!("$ {line}\n  error: {e}");
                failed = true;
            }
        }
    }
    if failed {
        ExitCode::FAILURE
    } else {
        ExitCode::SUCCESS
    }
}

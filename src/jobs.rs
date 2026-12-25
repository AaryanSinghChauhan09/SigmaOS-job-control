// SPDX-License-Identifier: GPL-3.0-or-later
//! POSIX job-control table model.
//!
//! Tracks process-group jobs per terminal: foreground/background/
//! stopped states, the terminal's foreground pgid, and the signal
//! decisions a shell would make (`tcsetpgrp`, SIGTSTP/SIGTTIN/SIGTTOU/
//! SIGCONT routing). Mechanism only — no real signals or process
//! groups; callers map decisions onto `kill(2)`/`tcsetpgrp(2)`.

use std::collections::BTreeMap;
use std::fmt;

/// Errors from job-table operations.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum JobError {
    /// No job with that pgid.
    NoSuchJob(i32),
    /// Job table is full.
    TableFull,
    /// Invalid pgid (must be > 1; pgid 0 is the swapper).
    BadPgid(i32),
    /// Operation not permitted in the job's current state.
    BadState {
        /// pgid involved.
        pgid: i32,
        /// What was attempted.
        action: &'static str,
        /// Current state name.
        state: &'static str,
    },
}

impl fmt::Display for JobError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::NoSuchJob(p) => write!(f, "no such job: pgid {p}"),
            Self::TableFull => write!(f, "job table full"),
            Self::BadPgid(p) => write!(f, "invalid pgid {p}"),
            Self::BadState {
                pgid,
                action,
                state,
            } => write!(f, "pgid {pgid}: cannot {action} while {state}"),
        }
    }
}

impl std::error::Error for JobError {}

/// Job state relative to the controlling terminal.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum JobState {
    /// Currently the terminal's foreground process group.
    Foreground,
    /// Running, but not the foreground group.
    Background,
    /// Stopped (SIGTSTP/SIGTTIN/SIGTTOU pending delivery).
    Stopped,
}

impl JobState {
    /// Display name for status output.
    pub fn as_str(&self) -> &'static str {
        match self {
            Self::Foreground => "foreground",
            Self::Background => "background",
            Self::Stopped => "stopped",
        }
    }
}

/// A job = one process group with a command line.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Job {
    /// Process group id (== leader pid).
    pub pgid: i32,
    /// Command line for `jobs` display.
    pub command: String,
    /// Current state.
    pub state: JobState,
}

/// Signal a shell would deliver for a job-control decision.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Signal {
    /// Continue a stopped job.
    SigCont,
    /// Stop (terminal-generated ^Z).
    SigTstp,
    /// Stop (background tried terminal I/O).
    SigTtou,
    /// Stop (background tried terminal read).
    SigTtin,
}

/// What the job layer decided for one operation.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct JobAction {
    /// Job affected (None for pure terminal ops).
    pub pgid: Option<i32>,
    /// Signal to send to the job's process group, if any.
    pub signal: Option<Signal>,
    /// Whether the terminal foreground pgid changes, and to what.
    pub new_foreground: Option<Option<i32>>,
    /// Human-readable description for `jobs`/logging.
    pub note: String,
}

/// The job table for one controlling terminal.
#[derive(Debug)]
pub struct JobTable {
    jobs: BTreeMap<i32, Job>,
    /// Terminal's current foreground pgid (None = shell itself).
    fg_pgid: Option<i32>,
    max_jobs: usize,
    next_job_no: i32,
}

impl Default for JobTable {
    fn default() -> Self {
        Self::new(64)
    }
}

impl JobTable {
    /// Table with a job capacity.
    pub fn new(max_jobs: usize) -> Self {
        Self {
            jobs: BTreeMap::new(),
            fg_pgid: None,
            max_jobs,
            next_job_no: 1,
        }
    }

    /// Register a newly launched job (starts in background).
    pub fn launch(&mut self, pgid: i32, command: impl Into<String>) -> Result<(), JobError> {
        if pgid <= 1 {
            return Err(JobError::BadPgid(pgid));
        }
        if self.jobs.contains_key(&pgid) {
            return Err(JobError::BadState {
                pgid,
                action: "launch",
                state: "already exists",
            });
        }
        if self.jobs.len() >= self.max_jobs {
            return Err(JobError::TableFull);
        }
        self.jobs.insert(
            pgid,
            Job {
                pgid,
                command: command.into(),
                state: JobState::Background,
            },
        );
        Ok(())
    }

    /// `fg %n` — bring job to foreground.
    ///
    /// Decisions: current fg job (if any) → background; target stopped →
    /// SIGCONT; terminal fg pgid → target pgid.
    pub fn put_in_foreground(&mut self, pgid: i32) -> Result<JobAction, JobError> {
        let state = self.jobs.get(&pgid).ok_or(JobError::NoSuchJob(pgid))?.state;
        if state == JobState::Foreground {
            return Ok(JobAction {
                pgid: Some(pgid),
                signal: None,
                new_foreground: None,
                note: format!("pgid {pgid} already foreground"),
            });
        }
        // Demote current foreground job.
        if let Some(cur) = self.fg_pgid {
            if cur != pgid {
                if let Some(j) = self.jobs.get_mut(&cur) {
                    j.state = JobState::Background;
                }
            }
        }
        let was_stopped = state == JobState::Stopped;
        let j = self.jobs.get_mut(&pgid).unwrap();
        j.state = JobState::Foreground;
        self.fg_pgid = Some(pgid);
        Ok(JobAction {
            pgid: Some(pgid),
            signal: if was_stopped {
                Some(Signal::SigCont)
            } else {
                None
            },
            new_foreground: Some(Some(pgid)),
            note: format!(
                "pgid {pgid} -> foreground{}",
                if was_stopped { " (SIGCONT)" } else { "" }
            ),
        })
    }

    /// `bg %n` — resume a stopped job in background.
    ///
    /// A foreground job cannot be "bg"'d (it's already running); a
    /// background job is a no-op; a stopped job gets SIGCONT.
    pub fn put_in_background(&mut self, pgid: i32) -> Result<JobAction, JobError> {
        let job = self.jobs.get(&pgid).ok_or(JobError::NoSuchJob(pgid))?;
        match job.state {
            JobState::Stopped => {
                let j = self.jobs.get_mut(&pgid).unwrap();
                j.state = JobState::Background;
                Ok(JobAction {
                    pgid: Some(pgid),
                    signal: Some(Signal::SigCont),
                    new_foreground: None,
                    note: format!("pgid {pgid} resumed in background (SIGCONT)"),
                })
            }
            JobState::Background => Ok(JobAction {
                pgid: Some(pgid),
                signal: None,
                new_foreground: None,
                note: format!("pgid {pgid} already background"),
            }),
            JobState::Foreground => Err(JobError::BadState {
                pgid,
                action: "bg",
                state: "foreground",
            }),
        }
    }

    /// `kill -STOP %n` or ^Z on the fg job — mark stopped.
    ///
    /// Stopping the foreground job also clears the terminal fg pgid
    /// (shell regains the terminal).
    pub fn stop(&mut self, pgid: i32) -> Result<JobAction, JobError> {
        let job = self.jobs.get(&pgid).ok_or(JobError::NoSuchJob(pgid))?;
        if job.state == JobState::Stopped {
            return Ok(JobAction {
                pgid: Some(pgid),
                signal: None,
                new_foreground: None,
                note: format!("pgid {pgid} already stopped"),
            });
        }
        let was_fg = job.state == JobState::Foreground;
        self.jobs.get_mut(&pgid).unwrap().state = JobState::Stopped;
        if was_fg {
            self.fg_pgid = None;
        }
        Ok(JobAction {
            pgid: Some(pgid),
            signal: Some(Signal::SigTstp),
            new_foreground: if was_fg { Some(None) } else { None },
            note: format!(
                "pgid {pgid} stopped{}",
                if was_fg { "; terminal fg cleared" } else { "" }
            ),
        })
    }

    /// Background job attempts terminal output → SIGTTOU stop.
    pub fn bg_tty_write(&mut self, pgid: i32) -> Result<JobAction, JobError> {
        self.stop_for_tty(pgid, Signal::SigTtou, "tty output")
    }

    /// Background job attempts terminal read → SIGTTIN stop.
    pub fn bg_tty_read(&mut self, pgid: i32) -> Result<JobAction, JobError> {
        self.stop_for_tty(pgid, Signal::SigTtin, "tty input")
    }

    fn stop_for_tty(&mut self, pgid: i32, sig: Signal, what: &str) -> Result<JobAction, JobError> {
        let job = self.jobs.get(&pgid).ok_or(JobError::NoSuchJob(pgid))?;
        if job.state != JobState::Background {
            return Ok(JobAction {
                pgid: Some(pgid),
                signal: None,
                new_foreground: None,
                note: format!("pgid {pgid} not background; no {what} stop"),
            });
        }
        self.jobs.get_mut(&pgid).unwrap().state = JobState::Stopped;
        Ok(JobAction {
            pgid: Some(pgid),
            signal: Some(sig),
            new_foreground: None,
            note: format!("pgid {pgid} stopped on background {what}"),
        })
    }

    /// Remove a job (after it exits and is reaped).
    pub fn remove(&mut self, pgid: i32) -> Result<Job, JobError> {
        if self.fg_pgid == Some(pgid) {
            self.fg_pgid = None;
        }
        self.jobs.remove(&pgid).ok_or(JobError::NoSuchJob(pgid))
    }

    /// `jobs` output rows: (job number, Job).
    pub fn jobs(&self) -> Vec<(i32, &Job)> {
        self.jobs
            .values()
            .enumerate()
            .map(|(i, j)| (self.next_job_no + i as i32, j))
            .collect()
    }

    /// Look up by pgid.
    pub fn get(&self, pgid: i32) -> Option<&Job> {
        self.jobs.get(&pgid)
    }

    /// Terminal foreground pgid.
    pub fn foreground(&self) -> Option<i32> {
        self.fg_pgid
    }

    /// Count of tracked jobs.
    pub fn len(&self) -> usize {
        self.jobs.len()
    }

    /// Whether the table is empty.
    pub fn is_empty(&self) -> bool {
        self.jobs.is_empty()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn launch_and_foreground() {
        let mut t = JobTable::new(8);
        t.launch(100, "vim file").unwrap();
        let a = t.put_in_foreground(100).unwrap();
        assert_eq!(a.signal, None);
        assert_eq!(a.new_foreground, Some(Some(100)));
        assert_eq!(t.foreground(), Some(100));
        assert_eq!(t.get(100).unwrap().state, JobState::Foreground);
    }

    #[test]
    fn fg_switch_demotes_previous() {
        let mut t = JobTable::new(8);
        t.launch(100, "a").unwrap();
        t.launch(200, "b").unwrap();
        t.put_in_foreground(100).unwrap();
        t.put_in_foreground(200).unwrap();
        assert_eq!(t.get(100).unwrap().state, JobState::Background);
        assert_eq!(t.get(200).unwrap().state, JobState::Foreground);
        assert_eq!(t.foreground(), Some(200));
    }

    #[test]
    fn stop_fg_clears_terminal() {
        let mut t = JobTable::new(8);
        t.launch(100, "a").unwrap();
        t.put_in_foreground(100).unwrap();
        let a = t.stop(100).unwrap();
        assert_eq!(a.signal, Some(Signal::SigTstp));
        assert_eq!(a.new_foreground, Some(None));
        assert_eq!(t.foreground(), None);
        assert_eq!(t.get(100).unwrap().state, JobState::Stopped);
    }

    #[test]
    fn bg_on_stopped_sends_sigcont() {
        let mut t = JobTable::new(8);
        t.launch(100, "a").unwrap();
        t.put_in_foreground(100).unwrap();
        t.stop(100).unwrap();
        let a = t.put_in_background(100).unwrap();
        assert_eq!(a.signal, Some(Signal::SigCont));
        assert_eq!(t.get(100).unwrap().state, JobState::Background);
    }

    #[test]
    fn bg_on_foreground_rejected() {
        let mut t = JobTable::new(8);
        t.launch(100, "a").unwrap();
        t.put_in_foreground(100).unwrap();
        assert!(matches!(
            t.put_in_background(100),
            Err(JobError::BadState { .. })
        ));
    }

    #[test]
    fn fg_on_stopped_sends_sigcont() {
        let mut t = JobTable::new(8);
        t.launch(100, "a").unwrap();
        t.stop(100).unwrap();
        let a = t.put_in_foreground(100).unwrap();
        assert_eq!(a.signal, Some(Signal::SigCont));
    }

    #[test]
    fn tty_violation_stops_bg_job() {
        let mut t = JobTable::new(8);
        t.launch(100, "a").unwrap();
        t.launch(200, "b").unwrap();
        t.put_in_foreground(200).unwrap();
        let a = t.bg_tty_write(100).unwrap();
        assert_eq!(a.signal, Some(Signal::SigTtou));
        assert_eq!(t.get(100).unwrap().state, JobState::Stopped);
        // foreground job writing is fine — no stop
        let a2 = t.bg_tty_write(200).unwrap();
        assert_eq!(a2.signal, None);
    }

    #[test]
    fn errors() {
        let mut t = JobTable::new(1);
        t.launch(100, "a").unwrap();
        assert!(matches!(t.launch(200, "b"), Err(JobError::TableFull)));
        assert!(matches!(t.launch(0, "x"), Err(JobError::BadPgid(0))));
        assert!(t.get(999).is_none());
        assert!(matches!(
            t.put_in_foreground(999),
            Err(JobError::NoSuchJob(999))
        ));
        assert!(t.remove(100).is_ok());
        assert!(t.is_empty());
    }

    #[test]
    fn jobs_listing_numbers() {
        let mut t = JobTable::new(8);
        t.launch(100, "a").unwrap();
        t.launch(200, "b").unwrap();
        let j = t.jobs();
        assert_eq!(j.len(), 2);
        assert_eq!(j[0].0, 1);
        assert_eq!(j[1].0, 2);
    }
}

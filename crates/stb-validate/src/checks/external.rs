//! A check that runs another program on the track folder, so a sim's own loader
//! (such as Formula Libre's headless AC1 loader) can join CI with no Rust code.
//!
//! Protocol: the program gets the track folder as its last argument. Each line it
//! prints to stdout starting with `error:` or `warning:` becomes a finding. A
//! non-zero exit with no `error:` line becomes one error carrying the last lines
//! of its output. A program that runs longer than [`TIMEOUT`] is killed.

use std::io::Read;
use std::process::{Command, Stdio};
use std::thread;
use std::time::{Duration, Instant};

use crate::check::{Check, Finding, Severity};
use crate::track::TrackFolder;

/// Longest a program may run before it is killed.
pub const TIMEOUT: Duration = Duration::from_mins(5);
/// Most output kept from each of the program's stdout and stderr, bytes.
pub const MAX_OUTPUT_BYTES: u64 = 1 << 20;
/// How often the program is polled for completion.
const POLL: Duration = Duration::from_millis(20);
/// Output lines quoted when a program fails without saying why.
const TAIL_LINES: usize = 10;
/// Line prefixes that become findings.
const PREFIXES: [(&str, Severity); 2] =
    [("error:", Severity::Error), ("warning:", Severity::Warning)];

/// Runs `program` with `args` and the track folder.
pub struct External {
    /// The check id, chosen by whoever adds it (such as `formula-libre`).
    id: String,
    /// What it verifies, for reports.
    description: String,
    /// The program to run.
    program: String,
    /// Arguments before the track folder.
    args: Vec<String>,
    /// Longest run allowed.
    timeout: Duration,
}

impl External {
    /// A check named `id` that runs `program args... <track folder>`.
    #[must_use]
    pub fn new(id: &str, program: &str, args: &[String]) -> Self {
        Self {
            id: id.to_owned(),
            description: format!("external loader: {program}"),
            program: program.to_owned(),
            args: args.to_vec(),
            timeout: TIMEOUT,
        }
    }

    /// The same check with another time limit.
    #[must_use]
    pub fn with_timeout(mut self, timeout: Duration) -> Self {
        self.timeout = timeout;
        self
    }

    /// Runs the program to the end or the time limit; returns success and the combined output.
    fn execute(&self, track: &TrackFolder) -> Result<(bool, String), String> {
        let mut child = Command::new(&self.program)
            .args(&self.args)
            .arg(track.root())
            .stdout(Stdio::piped())
            .stderr(Stdio::piped())
            .spawn()
            .map_err(|e| format!("cannot start {}: {e}", self.program))?;
        // Drain both pipes on their own threads so a chatty program cannot block on a full pipe.
        let drain = |pipe: Option<Box<dyn Read + Send>>| {
            thread::spawn(move || {
                let mut bytes = Vec::new();
                if let Some(mut pipe) = pipe {
                    // Keep at most MAX_OUTPUT_BYTES, then discard the rest so the program never blocks.
                    let _ = (&mut pipe).take(MAX_OUTPUT_BYTES).read_to_end(&mut bytes);
                    let _ = std::io::copy(&mut pipe, &mut std::io::sink());
                }
                String::from_utf8_lossy(&bytes).into_owned()
            })
        };
        let stdout = drain(
            child
                .stdout
                .take()
                .map(|p| Box::new(p) as Box<dyn Read + Send>),
        );
        let stderr = drain(
            child
                .stderr
                .take()
                .map(|p| Box::new(p) as Box<dyn Read + Send>),
        );
        let started = Instant::now();
        loop {
            match child.try_wait() {
                Ok(Some(status)) => {
                    let out = stdout.join().unwrap_or_default();
                    let err = stderr.join().unwrap_or_default();
                    return Ok((status.success(), format!("{out}{err}")));
                }
                Ok(None) => {}
                Err(e) => return Err(e.to_string()),
            }
            if started.elapsed() > self.timeout {
                // Kill and reap so no zombie is left. The reader threads are not joined: a
                // grandchild may still hold the pipes, and they end on their own when it exits.
                let _ = child.kill();
                let _ = child.wait();
                let secs = self.timeout.as_secs();
                return Err(format!("{} did not finish within {secs} s", self.program));
            }
            thread::sleep(POLL);
        }
    }
}

/// The findings a program's output reports, by line prefix.
fn parse_findings(text: &str) -> Vec<Finding> {
    text.lines()
        .filter_map(|line| {
            let line = line.trim();
            PREFIXES.iter().find_map(|(prefix, severity)| {
                line.strip_prefix(prefix)
                    .map(|rest| Finding::new(*severity, None, rest.trim()))
            })
        })
        .collect()
}

impl Check for External {
    fn id(&self) -> &str {
        &self.id
    }

    fn description(&self) -> &str {
        &self.description
    }

    fn run(&self, track: &TrackFolder) -> Vec<Finding> {
        // Reported findings first; a failure that reported none still fails, with the output's tail.
        let (success, text) = match self.execute(track) {
            Ok(result) => result,
            Err(e) => return vec![Finding::new(Severity::Error, None, e)],
        };
        let mut findings = parse_findings(&text);
        if !success && findings.iter().all(|f| f.severity != Severity::Error) {
            let lines: Vec<&str> = text.lines().collect();
            let tail = lines[lines.len().saturating_sub(TAIL_LINES)..].join(" / ");
            findings.push(Finding::new(
                Severity::Error,
                None,
                format!("{} failed: {tail}", self.program),
            ));
        }
        findings
    }
}

#[cfg(test)]
mod tests;

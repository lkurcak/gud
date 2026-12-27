use crate::git;
use std::process::Child;
use std::time::{Duration, Instant};

/// Fetches from all remotes in the background: once at startup, then periodically.
/// Whoever waits for input has to call `poll` meanwhile, as there is no thread behind it.
pub struct Fetcher {
    interval: Duration,
    /// When to start the next fetch, if there is to be one.
    next: Option<Instant>,
    running: Option<Child>,
}

impl Fetcher {
    /// Starts fetching unless disabled by `--no-fetch` or `gud.autoFetch`, or there are no remotes.
    pub fn start(enabled: bool) -> Option<Self> {
        let (config_enabled, interval) = git::auto_fetch_config();
        if !enabled || !config_enabled || !git::has_remotes() {
            return None;
        }
        Some(Self {
            interval: Duration::from_secs(interval),
            next: Some(Instant::now()),
            running: None,
        })
    }

    /// Starts a fetch if one is due. Returns whether one has succeeded since the last call.
    pub fn poll(&mut self) -> bool {
        if let Some(fetch) = &mut self.running {
            // Failures (offline, credentials needed, ...) are ignored; just try again later.
            let succeeded = match fetch.try_wait() {
                Ok(None) => return false,
                Ok(Some(status)) => status.success(),
                Err(_) => false,
            };
            self.running = None;
            self.schedule();
            return succeeded;
        }
        if self.next.is_some_and(|next| next <= Instant::now()) {
            self.running = git::start_fetch().ok();
            self.schedule();
        }
        false
    }

    /// Sets when the next fetch is due, counting from now. An interval of 0 means never.
    fn schedule(&mut self) {
        self.next = if self.interval.is_zero() {
            None
        } else {
            Instant::now().checked_add(self.interval)
        };
    }
}

/// Stops a fetch that is still running: a `git pull` made while it goes on can fail, as
/// both update the same refs. Windows has no signal that lets git remove its lock files
/// first, so there it runs on.
#[cfg(unix)]
impl Drop for Fetcher {
    fn drop(&mut self) {
        use rustix::process::{Pid, Signal, kill_process_group};

        let Some(mut fetch) = self.running.take() else {
            return;
        };
        let group = Pid::from_child(&fetch);
        let _ = kill_process_group(group, Signal::TERM);
        // One that stopped to ask something of the terminal only ends once it continues.
        let _ = kill_process_group(group, Signal::CONT);
        // Give it time to clean up, but never let it keep gud from exiting.
        let deadline = Instant::now() + Duration::from_secs(1);
        while matches!(fetch.try_wait(), Ok(None)) && Instant::now() < deadline {
            std::thread::sleep(Duration::from_millis(2));
        }
    }
}

#[cfg(all(test, unix))]
mod tests {
    use super::*;
    use std::io::{BufRead, BufReader, Read};
    use std::os::unix::process::CommandExt;
    use std::process::{Command, Stdio};

    #[test]
    fn dropping_it_stops_the_fetch_and_what_that_started() {
        let mut fetch = Command::new("sh")
            .args(["-c", "sleep 30 & echo started; wait"])
            .stdout(Stdio::piped())
            .process_group(0)
            .spawn()
            .unwrap();
        let mut stdout = BufReader::new(fetch.stdout.take().unwrap());
        stdout.read_line(&mut String::new()).unwrap();

        let start = Instant::now();
        drop(Fetcher {
            interval: Duration::ZERO,
            next: None,
            running: Some(fetch),
        });
        // Ends only when the shell and its `sleep`, which has the same stdout, are both gone.
        stdout.read_to_string(&mut String::new()).unwrap();
        assert!(start.elapsed() < Duration::from_secs(20));
    }
}

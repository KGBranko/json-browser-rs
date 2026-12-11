//! Poll the launch document by path so editor rename-and-replace saves work.
use crate::{App, Source};
use std::{
    ffi::OsString,
    fs,
    path::{Path, PathBuf},
    time::{Duration, Instant, SystemTime},
};

const INTERVAL: Duration = Duration::from_millis(250);

pub struct FileWatch {
    path: PathBuf,
    stamp: Option<(SystemTime, u64)>,
    settling: bool,
    next: Instant,
}

fn stamp(path: &Path) -> Option<(SystemTime, u64)> {
    let meta = fs::metadata(path).ok()?;
    Some((meta.modified().ok()?, meta.len()))
}

impl FileWatch {
    pub fn from_args(args: &[OsString]) -> Result<Option<Self>, Box<dyn std::error::Error>> {
        if args.first().is_none_or(|arg| arg != "--watch") {
            return Ok(None);
        }
        let usage = "usage: json-browser --watch FILE.json (one local file)";
        if args.len() != 2 || args[1].as_encoded_bytes().starts_with(b"--") {
            return Err(usage.into());
        }
        let Source::File(path) = Source::from_argument(&args[1])? else {
            return Err(usage.into());
        };
        Ok(Some(Self {
            stamp: stamp(&path),
            path,
            settling: false,
            next: Instant::now() + INTERVAL,
        }))
    }

    // A manual refresh acknowledges the same save, even when validation fails.
    pub fn acknowledge(&mut self, source: Option<&Source>) {
        if matches!(source, Some(Source::File(path)) if *path == self.path) {
            self.stamp = stamp(&self.path);
            self.settling = false;
        }
    }

    fn changed(&mut self, now: Instant) -> bool {
        if now < self.next {
            return false;
        }
        self.next = now + INTERVAL;
        let current = stamp(&self.path);
        if current != self.stamp {
            self.stamp = current;
            self.settling = true;
            return false;
        }
        std::mem::take(&mut self.settling)
    }
}

impl App {
    pub(super) fn poll_watch(&mut self, now: Instant) -> Option<Instant> {
        let watch = self.watch.as_mut()?;
        // A user navigation or open dialog takes priority over an automatic reload.
        // Its completion will wake the event loop so polling can resume.
        if self.pending_load.is_some() || self.bar.picker.is_pending() {
            return None;
        }
        let changed = watch.changed(now);
        let next = watch.next;
        if changed && let Err(error) = self.reload() {
            self.report_load_error("watch", error);
        }
        Some(next)
    }
}

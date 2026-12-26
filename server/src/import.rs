//! A one-time copy of LoopX's Creator data. LoopX's folder is only ever read.

use crate::creator::{jobs, state};
use crate::support::{fsio, process};
use serde_json::Value;
use std::path::Path;

#[derive(Debug, Default, PartialEq)]
pub struct Summary {
    pub jobs: usize,
    /// Jobs still running in LoopX, which keeps them.
    pub skipped: usize,
    pub marks: bool,
}

/// Copy `from` (`~/.loopx`) into `to` (`~/.cutroo`). Refused when `to` already holds jobs
/// or marks. Everything is copied to a folder beside the target first, so a failure half
/// way leaves no partial import.
pub fn run(from: &Path, to: &Path) -> Result<Summary, String> {
    let old_jobs = from.join("creator/jobs");
    let old_state = from.join("creator.json");
    if !old_jobs.is_dir() && !old_state.is_file() {
        return Err(format!("nothing to import in {}", from.display()));
    }
    let (new_jobs, new_state) = (jobs::jobs_dir(to), state::state_path(to));
    let has_jobs = std::fs::read_dir(&new_jobs).is_ok_and(|mut d| d.next().is_some());
    if has_jobs || new_state.exists() {
        return Err(format!(
            "{} already has data; nothing was changed",
            to.display()
        ));
    }
    let marks = match std::fs::read(&old_state) {
        Ok(b) => {
            if !serde_json::from_slice::<Value>(&b).is_ok_and(|v| v.is_object()) {
                return Err(format!("{} is not valid", old_state.display()));
            }
            Some(b)
        }
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => None,
        Err(e) => return Err(format!("cannot read {}: {e}", old_state.display())),
    };
    std::fs::create_dir_all(to).map_err(|e| e.to_string())?;
    let staging = to.join(".importing");
    let _ = std::fs::remove_dir_all(&staging);
    let mut summary = copy_jobs(&old_jobs, &staging).inspect_err(|_| {
        let _ = std::fs::remove_dir_all(&staging);
    })?;
    // An empty jobs folder may exist already; a rename needs it gone.
    let _ = std::fs::remove_dir(&new_jobs);
    std::fs::rename(&staging, &new_jobs).map_err(|e| e.to_string())?;
    if let Some(b) = marks {
        fsio::atomic_write(&new_state, &b).map_err(|e| e.to_string())?;
        summary.marks = true;
    }
    Ok(summary)
}

fn copy_jobs(from: &Path, to: &Path) -> Result<Summary, String> {
    let fail = |e: std::io::Error| format!("could not copy the jobs: {e}");
    std::fs::create_dir_all(to).map_err(fail)?;
    let mut summary = Summary::default();
    let Ok(entries) = std::fs::read_dir(from) else {
        return Ok(summary);
    };
    for entry in entries {
        let path = entry.map_err(fail)?.path();
        let is_record = path.extension().is_some_and(|e| e == "json");
        let hidden = path
            .file_name()
            .is_some_and(|n| n.to_string_lossy().starts_with('.'));
        if !is_record || hidden {
            continue;
        }
        let text = std::fs::read(&path).map_err(fail)?;
        let Ok(record) = serde_json::from_slice::<Value>(&text) else {
            continue;
        };
        // Read, not settled through `jobs`, which would write into LoopX's folder.
        let pid = record.get("pid").and_then(Value::as_i64);
        if record["state"] == "running" && pid.is_none_or(process::process_alive) {
            summary.skipped += 1;
            continue;
        }
        let name = path.file_name().unwrap_or_default();
        fsio::atomic_write(&to.join(name), &text).map_err(fail)?;
        let log = path.with_extension("log");
        // A log that is a link could point anywhere; only a real file is copied. The copy
        // keeps the log's time, which is when the job ended.
        if let Ok(m) = std::fs::symlink_metadata(&log) {
            if m.is_file() {
                let copy = to.join(log.file_name().unwrap_or_default());
                std::fs::copy(&log, &copy).map_err(fail)?;
                let time = m.modified().map_err(fail)?;
                std::fs::File::options()
                    .append(true)
                    .open(&copy)
                    .and_then(|f| f.set_modified(time))
                    .map_err(fail)?;
            }
        }
        summary.jobs += 1;
    }
    Ok(summary)
}

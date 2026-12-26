//! One Slack message per finished job (done, failed, or exited cleanly with nothing
//! produced), once, however often [`notify_finished`] is called.

use super::jobs::{self, JobRecord};
use super::videos::{self, VideoProject};
use crate::support::slack::{Field, Link, Report, State, Status};
use chrono::{DateTime, Utc};
use serde_json::{json, Value};
use std::path::Path;

/// How many notified job ids are remembered.
const REMEMBERED: usize = 500;

/// An address or topic for one line: no scheme, at most 60 characters.
fn short(key: &str) -> String {
    let bare = key
        .trim_start_matches("https://")
        .trim_start_matches("http://");
    if bare.chars().count() <= 60 {
        return bare.to_string();
    }
    let cut: String = bare.chars().take(60).collect();
    format!("{cut}…")
}

fn finished_at(rec: &JobRecord) -> Option<DateTime<Utc>> {
    jobs::ended_time(rec)
        .map(DateTime::<Utc>::from)
        .or_else(|| {
            DateTime::parse_from_rfc3339(&rec.started_at)
                .ok()
                .map(|t| t.with_timezone(&Utc))
        })
}

fn took(rec: &JobRecord) -> Option<String> {
    let start = DateTime::parse_from_rfc3339(&rec.started_at).ok()?;
    let secs = (finished_at(rec)? - start.with_timezone(&Utc))
        .num_seconds()
        .max(0);
    Some(if secs >= 60 {
        format!("{}m {:02}s", secs / 60, secs % 60)
    } else {
        format!("{secs}s")
    })
}

fn platform_label(key: &str) -> Option<&'static str> {
    match key {
        "wechat" => Some("WeChat Channels"),
        "douyin" => Some("Douyin"),
        "linkedin" => Some("LinkedIn"),
        "facebook" => Some("Facebook"),
        _ => None,
    }
}

/// The Slack message for a finished job. `video` is the project a finished Generate job
/// produced, when it could be found: the message then names it instead of its address.
pub fn finished_report(dir: &Path, rec: &JobRecord, video: Option<&VideoProject>) -> Report {
    let generate = rec.kind.makes_video();
    let (title, state, status, summary) = match (rec.state.as_str(), generate) {
        ("done", true) => (
            "Video generated",
            State::Done,
            "Finished",
            "A new short video is ready to review under Videos.",
        ),
        ("done", false) => (
            "Video search finished",
            State::Done,
            "Finished",
            "The results are in Library.",
        ),
        ("no_output", true) => (
            "Video generation produced no video",
            State::Failed,
            "No video produced",
            "The run ended without error but no video file was written. Open its log under Jobs.",
        ),
        ("incomplete", _) => (
            "Video generation incomplete",
            State::Failed,
            "Incomplete",
            "The agent finished but says the video still needs work. Open its log under Jobs.",
        ),
        ("no_output", false) => (
            "Video search found nothing",
            State::Failed,
            "No results",
            "The run ended without error but wrote no results. Open its log under Jobs.",
        ),
        (_, true) => (
            "Video generation failed",
            State::Failed,
            "Failed",
            "The run did not finish. Open its log under Jobs.",
        ),
        (_, false) => (
            "Video search failed",
            State::Failed,
            "Failed",
            "The run did not finish. Open its log under Jobs.",
        ),
    };
    let video = video.filter(|_| generate && state == State::Done);
    let (title, summary) = match video {
        Some(v) if !v.title.trim().is_empty() => (
            format!("Video ready: {}", v.title.trim()),
            format!(
                "\u{201c}{}\u{201d} was made from {}. Review it under Videos.",
                v.title.trim(),
                short(&rec.key)
            ),
        ),
        _ => (title.to_string(), summary.to_string()),
    };
    let mut fields = Vec::new();
    if let Some(v) = video.filter(|v| !v.title.trim().is_empty()) {
        fields.push(Field {
            label: "Video".into(),
            value: v.title.trim().to_string(),
            url: None,
        });
    }
    fields.push(Field {
        label: if generate { "Made from" } else { "Topic" }.into(),
        value: short(&rec.key),
        url: rec.key.starts_with("https://").then(|| rec.key.clone()),
    });
    if let Some(mp4) = video.and_then(|v| v.mp4.as_ref()) {
        fields.push(Field {
            label: "File".into(),
            value: mp4.display().to_string(),
            url: None,
        });
    }
    if video.is_some() {
        let names: Vec<&str> = rec
            .options
            .platforms
            .iter()
            .filter_map(|k| platform_label(k))
            .collect();
        if !names.is_empty() {
            fields.push(Field {
                label: "Publish text for".into(),
                value: names.join(", "),
                url: None,
            });
        }
    }
    if state == State::Failed {
        if let Some(p) = jobs::progress(dir, &rec.id) {
            fields.push(Field {
                label: "Got as far as".into(),
                value: p.label.to_string(),
                url: None,
            });
        }
    }
    if let Some(t) = took(rec) {
        fields.push(Field {
            label: "Took".into(),
            value: t,
            url: None,
        });
    }
    Report {
        title,
        status: Some(Status {
            state,
            text: status.into(),
        }),
        summary: Some(summary),
        fields,
        footer: vec![Link {
            text: "Cutroo".into(),
            url: None,
        }],
    }
}

/// The video project a finished Generate job wrote, found by its source and the window it ran in.
fn produced_video<'a>(rec: &JobRecord, projects: &'a [VideoProject]) -> Option<&'a VideoProject> {
    if !rec.kind.makes_video() || rec.state != "done" {
        return None;
    }
    let since = jobs::started_time(rec)?;
    let until = jobs::ended_time(rec).map(|t| t + std::time::Duration::from_secs(5));
    videos::project_between(projects, &rec.key, since, until)
}

fn read_notified(path: &Path) -> Option<Vec<String>> {
    let v: Value = serde_json::from_str(&std::fs::read_to_string(path).ok()?).ok()?;
    Some(
        v.as_array()?
            .iter()
            .filter_map(|x| x.as_str().map(str::to_string))
            .collect(),
    )
}

fn write_notified(path: &Path, ids: &[String]) {
    let keep = &ids[ids.len().saturating_sub(REMEMBERED)..];
    if let Some(parent) = path.parent() {
        let _ = std::fs::create_dir_all(parent);
    }
    let _ = crate::support::fsio::atomic_write_json(&json!(keep), path);
}

/// Send one message for every finished job (done, failed or no output) not yet
/// announced, oldest first, and remember it. `send` posts a report and says whether it
/// went out; a job is remembered either way, so a missing Slack setup is not retried
/// forever. The first call ever only records what already finished, so turning this on
/// never replays old history. Returns how many were sent.
pub fn notify_finished(
    dir: &Path,
    notified_path: &Path,
    user_home: &Path,
    send: &dyn Fn(&Report) -> bool,
) -> usize {
    let listed = jobs::list_jobs(dir);
    if let Some(known) = read_notified(notified_path) {
        let new = |j: &JobRecord| j.state != "running" && !known.contains(&j.id);
        if !listed.iter().any(new) {
            return 0;
        }
    }
    let settled = jobs::settle_outputs(listed, user_home);
    let finished: Vec<&JobRecord> = settled
        .iter()
        .filter(|j| {
            matches!(
                j.state.as_str(),
                "done" | "failed" | "no_output" | "incomplete"
            )
        })
        .collect();
    let Some(mut known) = read_notified(notified_path) else {
        let ids: Vec<String> = finished.iter().rev().map(|j| j.id.clone()).collect();
        write_notified(notified_path, &ids);
        return 0;
    };
    let projects = if finished
        .iter()
        .any(|j| j.state == "done" && j.kind.makes_video())
    {
        videos::list_projects(&videos::videos_root(user_home)).0
    } else {
        Vec::new()
    };
    let mut sent = 0;
    for rec in finished.iter().rev() {
        if known.contains(&rec.id) {
            continue;
        }
        let video = produced_video(rec, &projects);
        if send(&finished_report(dir, rec, video)) {
            sent += 1;
        }
        known.push(rec.id.clone());
    }
    write_notified(notified_path, &known);
    sent
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::cell::RefCell;

    fn record(dir: &Path, id: &str, kind: &str, key: &str, alive: bool, started: &str, log: &str) {
        let pid = if alive {
            i64::from(std::process::id())
        } else {
            let mut c = std::process::Command::new("true").spawn().unwrap();
            c.wait().unwrap();
            i64::from(c.id())
        };
        std::fs::create_dir_all(dir).unwrap();
        std::fs::write(
            dir.join(format!("{id}.json")),
            json!({"id": id, "kind": kind, "key": key, "state": "running", "pid": pid,
                   "started_at": started})
            .to_string(),
        )
        .unwrap();
        std::fs::write(dir.join(format!("{id}.log")), log).unwrap();
    }

    fn step(cmd: &str) -> String {
        format!(
            "{}\n",
            json!({"type": "assistant", "message": {"content": [
                {"type": "tool_use", "name": "Bash", "input": {"command": cmd}}]}})
        )
    }

    fn now() -> DateTime<Utc> {
        Utc::now()
    }

    fn stamp(ago_minutes: i64) -> String {
        (now() - chrono::Duration::minutes(ago_minutes)).to_rfc3339()
    }

    fn result_line(text: &str) -> String {
        format!(
            "{}\n",
            serde_json::json!({"type": "result", "subtype": "success", "is_error": false, "result": text})
        )
    }

    #[test]
    fn a_clean_exit_whose_closing_result_says_incomplete_reads_failed_with_the_reason() {
        let d = tempfile::tempdir().unwrap();
        let home = tempfile::tempdir().unwrap();
        let log = [
            result_line(
                "Rendered a draft.\nResult: incomplete — the 864 px crop check was not done",
            ),
            "cutroo-exit=0\n".to_string(),
        ]
        .concat();
        record(
            d.path(),
            "20261105T000001-gen000000",
            "generate",
            "https://x.io/a",
            false,
            &stamp(5),
            &log,
        );
        let settled = jobs::settle_outputs(jobs::list_jobs(d.path()), home.path());
        assert_eq!(settled[0].state, "incomplete");
        assert_eq!(
            jobs::incomplete_reason(&settled[0]).as_deref(),
            Some("the 864 px crop check was not done")
        );
        let r = finished_report(d.path(), &settled[0], None);
        assert_eq!(r.title, "Video generation incomplete");
        assert_eq!(r.status.as_ref().unwrap().state, State::Failed);
        // A "Result: complete" closing line, or none (older runs), changes nothing.
        let ok = [
            result_line("All good.\nResult: complete"),
            "cutroo-exit=0\n".to_string(),
        ]
        .concat();
        record(
            d.path(),
            "20261105T000002-gen000000",
            "generate",
            "https://x.io/b",
            false,
            &stamp(4),
            &ok,
        );
        let settled = jobs::settle_outputs(jobs::list_jobs(d.path()), home.path());
        let second = settled
            .iter()
            .find(|j| j.id.ends_with("000002-gen000000"))
            .unwrap();
        assert_ne!(second.state, "incomplete");
        assert!(jobs::incomplete_reason(second).is_none());
    }

    #[test]
    fn the_slack_message_says_what_happened_and_where_it_got_to() {
        let d = tempfile::tempdir().unwrap();
        let home = tempfile::tempdir().unwrap();
        record(
            d.path(),
            "20261105T000001-gen000000",
            "generate",
            "https://www.ted.com/talks/x",
            false,
            &stamp(5),
            &[
                step("python scripts/transcribe.py a.wav"),
                "cutroo-exit=1\n".to_string(),
            ]
            .concat(),
        );
        let settled = jobs::settle_outputs(jobs::list_jobs(d.path()), home.path());
        let r = finished_report(d.path(), &settled[0], None);
        assert_eq!(r.title, "Video generation failed");
        assert_eq!(r.status.as_ref().unwrap().state, State::Failed);
        let field = |l: &str| {
            r.fields
                .iter()
                .find(|f| f.label == l)
                .map(|f| f.value.clone())
        };
        assert_eq!(field("Made from").as_deref(), Some("www.ted.com/talks/x"));
        assert_eq!(
            r.fields[0].url.as_deref(),
            Some("https://www.ted.com/talks/x")
        );
        assert_eq!(field("Got as far as").as_deref(), Some("Transcribe"));
        assert!(field("Took").is_some());
        // A search: a topic, never a link.
        record(
            d.path(),
            "20261105T000002-scout000",
            "scout",
            "<!channel> leadership",
            false,
            &stamp(5),
            "cutroo-exit=1\n",
        );
        let settled = jobs::settle_outputs(jobs::list_jobs(d.path()), home.path());
        let scout = settled
            .iter()
            .find(|j| j.kind == jobs::JobKind::Scout)
            .unwrap();
        let r = finished_report(d.path(), scout, None);
        assert_eq!(r.title, "Video search failed");
        assert_eq!(r.fields[0].label, "Topic");
        assert!(r.fields[0].url.is_none());
    }

    #[test]
    fn a_finished_video_is_named_by_its_title_with_where_it_is_and_what_it_carries() {
        let d = tempfile::tempdir().unwrap();
        let home = tempfile::tempdir().unwrap();
        record(
            d.path(),
            "20261105T000001-gen000000",
            "generate",
            "https://www.ted.com/talks/x",
            false,
            &stamp(5),
            "cutroo-exit=0\n",
        );
        let mut rec = jobs::list_jobs(d.path()).remove(0);
        rec.state = "done".into();
        rec.options.platforms = vec!["wechat".into(), "linkedin".into()];
        let video = videos::VideoProject {
            slug: "tim".into(),
            title: "Procrastinator".into(),
            source_url: Some("https://www.ted.com/talks/x".into()),
            mp4: Some(home.path().join("output/final/tim/tim.mp4")),
            ..Default::default()
        };
        let r = finished_report(d.path(), &rec, Some(&video));
        assert_eq!(r.title, "Video ready: Procrastinator");
        let summary = r.summary.clone().unwrap();
        assert!(
            summary.contains("Procrastinator") && summary.contains("www.ted.com/talks/x"),
            "{summary}"
        );
        let field = |l: &str| {
            r.fields
                .iter()
                .find(|f| f.label == l)
                .map(|f| f.value.clone())
        };
        assert_eq!(field("Video").as_deref(), Some("Procrastinator"));
        assert_eq!(
            field("Publish text for").as_deref(),
            Some("WeChat Channels, LinkedIn")
        );
        assert!(field("File").unwrap().ends_with("output/final/tim/tim.mp4"));
        assert!(field("Took").is_some());
    }

    #[test]
    fn each_finished_job_is_announced_once_and_history_is_not_replayed() {
        let d = tempfile::tempdir().unwrap();
        let home = tempfile::tempdir().unwrap();
        let notified = d.path().join("notified.json");
        // History from before notifications existed.
        record(
            d.path(),
            "20261105T000001-old000000",
            "generate",
            "https://x.io/old",
            false,
            &stamp(500),
            "boom\n",
        );
        let sent = RefCell::new(Vec::<String>::new());
        let send = |r: &Report| {
            sent.borrow_mut().push(r.title.clone());
            true
        };
        assert_eq!(
            notify_finished(d.path(), &notified, home.path(), &send),
            0,
            "first call records only"
        );
        assert!(sent.borrow().is_empty());
        // A new failure, a running job and a stopped one.
        record(
            d.path(),
            "20261105T000002-new000000",
            "generate",
            "https://x.io/new",
            false,
            &stamp(2),
            "boom\n",
        );
        record(
            d.path(),
            "20261105T000003-live00000",
            "scout",
            "q",
            true,
            &stamp(1),
            "",
        );
        assert_eq!(notify_finished(d.path(), &notified, home.path(), &send), 1);
        assert_eq!(sent.borrow().as_slice(), ["Video generation failed"]);
        // Again: nothing new.
        assert_eq!(notify_finished(d.path(), &notified, home.path(), &send), 0);
        assert_eq!(sent.borrow().len(), 1);
    }

    #[test]
    fn a_failed_send_is_not_retried_forever() {
        let d = tempfile::tempdir().unwrap();
        let home = tempfile::tempdir().unwrap();
        let notified = d.path().join("notified.json");
        assert_eq!(
            notify_finished(d.path(), &notified, home.path(), &|_| true),
            0
        );
        record(
            d.path(),
            "20261105T000002-new000000",
            "generate",
            "https://x.io/new",
            false,
            &stamp(2),
            "boom\n",
        );
        let tries = RefCell::new(0);
        let send = |_: &Report| {
            *tries.borrow_mut() += 1;
            false
        };
        assert_eq!(notify_finished(d.path(), &notified, home.path(), &send), 0);
        assert_eq!(notify_finished(d.path(), &notified, home.path(), &send), 0);
        assert_eq!(*tries.borrow(), 1);
    }

    #[test]
    fn nothing_new_to_announce_leaves_the_record_alone() {
        use std::os::unix::fs::MetadataExt;
        let d = tempfile::tempdir().unwrap();
        let home = tempfile::tempdir().unwrap();
        let (dir, seen) = (d.path().join("jobs"), d.path().join("notified.json"));
        let id = "20261105T000001-gen000000";
        record(
            &dir,
            id,
            "generate",
            "https://x.io/a",
            false,
            &stamp(5),
            "cutroo-exit=1\n",
        );
        let run = || notify_finished(&dir, &seen, home.path(), &|_| true);
        assert_eq!(run(), 0, "the first call only records");
        let ino = std::fs::metadata(&seen).unwrap().ino();
        assert_eq!(run(), 0);
        assert_eq!(std::fs::metadata(&seen).unwrap().ino(), ino);
        record(
            &dir,
            "20261105T000002-gen000000",
            "generate",
            "https://x.io/b",
            false,
            &stamp(4),
            "cutroo-exit=1\n",
        );
        assert_eq!(run(), 1, "a new one is still announced");
    }
}

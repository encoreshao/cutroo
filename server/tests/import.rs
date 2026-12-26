use cutroo::creator::{jobs, state};
use cutroo::import::{run, Summary};
use std::collections::BTreeMap;
use std::path::Path;

fn job(dir: &Path, id: &str, state: &str, pid: u32) {
    std::fs::create_dir_all(dir).unwrap();
    let rec = serde_json::json!({"id": id, "kind": "generate", "key": "https://x.io/a", "state": state,
        "pid": pid, "started_at": "2026-11-05T00:00:00Z"});
    std::fs::write(dir.join(format!("{id}.json")), rec.to_string()).unwrap();
    std::fs::write(dir.join(format!("{id}.log")), "x\nloopx-exit=0\n").unwrap();
}

/// Every file under `dir` with its content.
fn files(dir: &Path) -> BTreeMap<String, Vec<u8>> {
    let mut out = BTreeMap::new();
    for e in std::fs::read_dir(dir).into_iter().flatten().flatten() {
        let p = e.path();
        if p.is_dir() {
            out.extend(files(&p));
        } else {
            out.insert(p.display().to_string(), std::fs::read(&p).unwrap());
        }
    }
    out
}

/// A pid no process has: a child that has already been waited for.
fn dead_pid() -> u32 {
    let mut c = std::process::Command::new("/usr/bin/true").spawn().unwrap();
    c.wait().unwrap();
    c.id()
}

#[test]
fn copies_jobs_and_marks_once_and_never_touches_loopx() {
    let d = tempfile::tempdir().unwrap();
    let (from, to) = (d.path().join("loopx"), d.path().join("cutroo"));
    let old = from.join("creator/jobs");
    job(&old, "20261105T000001-done0001", "done", 1);
    // It ended while LoopX was not looking: Cutroo settles its copy.
    job(&old, "20261105T000002-dead0002", "running", dead_pid());
    job(
        &old,
        "20261105T000003-live0003",
        "running",
        std::process::id(),
    );
    let marks =
        r#"{"approved":["a"],"published":{"a":["wechat"]},"settings":{"video_layout":"split"}}"#;
    std::fs::write(from.join("creator.json"), marks).unwrap();
    let ended = std::time::SystemTime::now() - std::time::Duration::from_secs(3600);
    let log = old.join("20261105T000001-done0001.log");
    std::fs::File::options()
        .append(true)
        .open(&log)
        .unwrap()
        .set_modified(ended)
        .unwrap();
    let before = files(&from);

    let s = run(&from, &to).unwrap();
    assert_eq!(
        s,
        Summary {
            jobs: 2,
            skipped: 1,
            marks: true
        }
    );
    let list = jobs::list_jobs(&jobs::jobs_dir(&to));
    assert_eq!(list.len(), 2);
    assert!(list.iter().all(|j| j.state == "done"), "{list:?}");
    let age = jobs::ended_time(&list[1])
        .unwrap()
        .elapsed()
        .unwrap()
        .as_secs();
    assert!(
        (3590..3700).contains(&age),
        "the time a job ended is kept: {age}"
    );
    let st = state::load(&state::state_path(&to));
    assert!(st.approved.contains("a") && st.published["a"] == ["wechat"]);
    assert_eq!(st.video_layout.as_deref(), Some("split"));

    let after = files(&to);
    assert!(run(&from, &to).unwrap_err().contains("already has data"));
    assert_eq!(files(&to), after);
    assert_eq!(files(&from), before);
}

#[test]
fn a_broken_or_missing_source_changes_nothing() {
    let d = tempfile::tempdir().unwrap();
    let (from, to) = (d.path().join("loopx"), d.path().join("cutroo"));
    assert!(run(&from, &to).is_err());
    job(
        &from.join("creator/jobs"),
        "20261105T000001-done0001",
        "done",
        1,
    );
    std::fs::write(from.join("creator.json"), "{broken").unwrap();
    assert!(run(&from, &to).is_err());
    assert!(files(&to).is_empty());
}

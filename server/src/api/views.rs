//! What each tab shows. Everything read from the skills' folders is untrusted text: it is
//! returned as data, and only `https://` addresses are returned as links.

use super::{blocking, not_found, Answer, Config};
use crate::creator::jobs::{self, JobKind, JobRecord};
use crate::creator::scout::{self, ScoutRun, Source};
use crate::creator::state::{self, CreatorState, PublishLevel, Record};
use crate::creator::videos::{self, VideoProject};
use crate::creator::{
    default_platforms, layouts, logfmt, skills, spawn, templates, valid_source_url, voices,
    PLATFORMS,
};
use crate::support::cli::{installed_program, CLIS};
use axum::extract::{Path as Url, State};
use axum::Json;
use serde_json::{json, Value};
use std::collections::{HashMap, HashSet};
use std::path::Path;
use std::sync::Arc;
use std::time::{Duration, UNIX_EPOCH};

/// Job rows returned, newest first; older records stay on disk until deleted.
const JOBS_SHOWN: usize = 200;

fn https_only(url: &str) -> Option<&str> {
    url.starts_with("https://").then_some(url)
}

/// The address a job would run on, or the address as it is when no job could.
fn source_key(url: &str) -> String {
    valid_source_url(url).unwrap_or_else(|_| url.to_string())
}

fn all_jobs(cfg: &Config) -> Vec<JobRecord> {
    jobs::settle_outputs(jobs::list_jobs(&cfg.jobs_dir()), &cfg.user_home)
}

fn progress_json(cfg: &Config, job: &JobRecord) -> Value {
    jobs::progress(&cfg.jobs_dir(), &job.id).map_or(
        Value::Null,
        |p| json!({"stage": p.stage, "total": p.total, "percent": p.percent, "label": p.label}),
    )
}

fn job_json(cfg: &Config, job: &JobRecord, title: Option<&String>) -> Value {
    let m = jobs::metrics(job);
    let running = job.state == "running";
    let started_ms = jobs::started_time(job)
        .and_then(|t| t.duration_since(UNIX_EPOCH).ok())
        .map(|d| d.as_millis() as u64);
    json!({
        "id": job.id,
        "kind": job.kind.as_str(),
        "key": job.key,
        "state": job.state,
        "started_at": job.started_at,
        "started_ms": started_ms,
        "title": title,
        "incomplete_reason": (job.state == "incomplete").then(|| jobs::incomplete_reason(job)).flatten(),
        "duration_secs": m.duration_secs,
        "cost_usd": m.cost_usd,
        "turns": m.turns,
        "progress": if running { progress_json(cfg, job) } else { Value::Null },
        "line": running.then(|| jobs::status_line(&cfg.jobs_dir(), &job.id)).flatten(),
    })
}

fn running(cfg: &Config, all: &[JobRecord], pick: impl Fn(JobKind) -> bool) -> Vec<Value> {
    all.iter()
        .filter(|j| j.state == "running" && pick(j.kind))
        .map(|j| job_json(cfg, j, None))
        .collect()
}

/// Address -> slug of the newest finished video made from it.
fn generated_map(projects: &[VideoProject]) -> HashMap<String, String> {
    let mut map = HashMap::new();
    for p in projects.iter().filter(|p| p.mp4.is_some()) {
        if let Some(u) = p.source_url.as_deref() {
            map.entry(source_key(u)).or_insert_with(|| p.slug.clone());
        }
    }
    map
}

fn source_json(s: &Source, all: &[JobRecord], generated: &HashMap<String, String>) -> Value {
    // Only an address that passes the job's own check can be generated.
    let usable = valid_source_url(&s.url).ok();
    let job = usable
        .as_deref()
        .and_then(|u| jobs::running(all, JobKind::Generate, u));
    json!({
        "rank": s.rank,
        "title": s.title,
        "url": https_only(&s.url),
        "usable_url": usable,
        "platform": s.platform,
        "channel": s.channel,
        "published": s.published,
        "duration_s": s.duration_s,
        "score": s.score,
        "grade": s.grade,
        "rationale": s.rationale,
        "handoff_ready": s.handoff_ready,
        "segments": s.segments.iter().map(|g| json!({"start": g.start, "end": g.end, "idea": g.idea})).collect::<Vec<_>>(),
        "generated_slug": usable.as_ref().and_then(|u| generated.get(u)),
        "running_job": job.map(|j| &j.id),
    })
}

fn run_json(run: &ScoutRun) -> Value {
    json!({"id": run.id, "generated_at": run.generated_at, "mode": run.mode, "query": run.query})
}

/// Every discovered video once (the newest run's copy wins), newest run first.
fn library_entries(runs: &[ScoutRun]) -> Vec<(&ScoutRun, &Source)> {
    let mut seen = HashSet::new();
    runs.iter()
        .flat_map(|r| r.sources.iter().map(move |s| (r, s)))
        .filter(|(_, s)| seen.insert(source_key(&s.url)))
        .collect()
}

fn current_layout(cfg: &Config) -> String {
    state::load(&cfg.state_path())
        .video_layout
        .filter(|_| layouts::supported(&cfg.engine_root()))
        .unwrap_or_else(|| layouts::DEFAULT.to_string())
}

pub async fn discover(State(cfg): State<Arc<Config>>) -> Answer {
    blocking(cfg, |cfg| {
        let root = cfg.scout_root();
        let (runs, errors) = scout::list_runs(&root);
        let all = all_jobs(cfg);
        let generated = generated_map(&videos::list_projects(&cfg.videos_root()).0);
        // The newest search, running or finished, else the newest catalog's.
        let latest = all
            .iter()
            .filter(|j| j.kind == JobKind::Scout)
            .max_by(|a, b| (&a.started_at, &a.id).cmp(&(&b.started_at, &b.id)))
            .map(|j| json!({"topic": j.key, "state": j.state, "at": j.started_at}))
            .or_else(|| {
                runs.first()
                    .map(|r| json!({"topic": r.query, "state": null, "at": r.generated_at}))
            });
        let run = runs.first().map(|r| {
            let mut v = run_json(r);
            v["sources"] = r
                .sources
                .iter()
                .map(|s| source_json(s, &all, &generated))
                .collect();
            v
        });
        Ok(Json(json!({
            "run": run,
            "latest": latest,
            "library_count": library_entries(&runs).len(),
            "skills_missing": !skills::missing_repos(&cfg.user_home).is_empty(),
            "running": running(cfg, &all, |k| k == JobKind::Scout),
            "layout": current_layout(cfg),
            "errors": errors,
            "root": root,
        })))
    })
    .await
}

pub async fn library(State(cfg): State<Arc<Config>>) -> Answer {
    blocking(cfg, |cfg| {
        let (runs, errors) = scout::list_runs(&cfg.scout_root());
        let all = all_jobs(cfg);
        let generated = generated_map(&videos::list_projects(&cfg.videos_root()).0);
        let entries: Vec<Value> = library_entries(&runs)
            .into_iter()
            .map(|(run, s)| {
                let mut v = source_json(s, &all, &generated);
                v["run"] = run_json(run);
                v
            })
            .collect();
        Ok(Json(json!({"entries": entries, "errors": errors})))
    })
    .await
}

pub async fn showcase(State(cfg): State<Arc<Config>>) -> Answer {
    blocking(cfg, |cfg| {
        let root = cfg.engine_root();
        let list = templates::list(&root);
        let pick = list
            .iter()
            .find(|t| t.id == templates::DEFAULT)
            .or(list.first())
            .map(|t| &t.id);
        let ready = voices::cosyvoice_ready(&cfg.user_home);
        let cloned = if ready {
            voices::list(&spawn::generate_dir(&cfg.user_home))
        } else {
            Vec::new()
        };
        let script = root.join("scripts/showcase/setup_cosyvoice.sh");
        let script = match script.strip_prefix(&cfg.user_home) {
            Ok(rest) => format!("~/{}", rest.display()),
            Err(_) => script.display().to_string(),
        };
        Ok(Json(json!({
            "templates": list.iter().map(|t| json!({
                "id": t.id, "name": t.name, "name_zh": t.name_zh, "description": t.description,
                "cover": t.cover.is_some(), "preview": t.preview.is_some(),
            })).collect::<Vec<_>>(),
            "default_template": pick,
            "voices": cloned.iter().map(|p| json!({"name": p.name, "language": p.language})).collect::<Vec<_>>(),
            "cloned_voices_ready": ready,
            "voice_setup_script": script,
            "running": running(cfg, &all_jobs(cfg), |k| k == JobKind::Showcase),
        })))
    })
    .await
}

fn hashtags(tags: &[String]) -> String {
    tags.iter()
        .map(|t| t.trim())
        .filter(|t| !t.is_empty())
        .map(|t| format!("#{}", t.trim_start_matches('#')))
        .collect::<Vec<_>>()
        .join(" ")
}

/// The platforms a video has publish text for.
pub fn available_platforms(p: &VideoProject) -> Vec<&'static str> {
    PLATFORMS
        .iter()
        .map(|(key, _, _)| *key)
        .filter(|key| p.copy(key).is_some())
        .collect()
}

fn file_name(p: &Path) -> Option<String> {
    p.file_name().map(|n| n.to_string_lossy().into_owned())
}

fn video_json(p: &VideoProject, st: &CreatorState, all: &[JobRecord]) -> Value {
    let key = p
        .source_url
        .as_deref()
        .and_then(|u| valid_source_url(u).ok());
    let mine = |j: &&JobRecord| j.kind.makes_video() && Some(&j.key) == key.as_ref();
    let rendering = all.iter().filter(mine).find(|j| j.state == "running");
    let approved = st.approved.contains(&p.slug);
    let available = available_platforms(p);
    let level = state::publish_level(st, &p.slug, &available);
    let status = match level {
        _ if rendering.is_some() => "rendering",
        PublishLevel::All => "published",
        PublishLevel::Partly => "partly",
        PublishLevel::None if approved => "approved",
        PublishLevel::None if p.mp4.is_some() => "ready",
        PublishLevel::None => "no_file",
    };
    let marked = st.published.get(&p.slug);
    let copies: Vec<Value> = available
        .iter()
        .filter_map(|key| {
            let c = p.copy(key)?;
            Some(json!({
                "platform": key,
                "title": c.title,
                "caption": c.caption,
                "hashtags": hashtags(&c.hashtags),
                "published": marked.is_some_and(|m| m.iter().any(|x| x == key)),
            }))
        })
        .collect();
    json!({
        "slug": p.slug,
        "title": p.title,
        "source_url": p.source_url.as_deref().and_then(https_only),
        "created_at": p.created_at,
        "video": p.mp4.as_deref().and_then(file_name),
        "cover": p.cover.as_deref().and_then(file_name),
        "approved": approved,
        "published": level == PublishLevel::All,
        "status": status,
        "copies": copies,
        "running_job": rendering.map(|j| &j.id),
        "last_job": all.iter().find(mine).map(|j| &j.id),
    })
}

pub async fn videos(State(cfg): State<Arc<Config>>) -> Answer {
    blocking(cfg, |cfg| {
        let root = cfg.videos_root();
        let (projects, mut errors) = videos::list_projects(&root);
        // Remember every listed video, so one whose files are later deleted elsewhere can
        // still be shown. A corrupt state file is left alone, and said so.
        if let Err(e) = state::sync_records(&cfg.state_path(), &projects) {
            errors.push(e);
        }
        let st = state::load(&cfg.state_path());
        let all = all_jobs(cfg);
        let mut gone: Vec<(&String, &Record)> = st
            .records
            .iter()
            .filter(|(slug, r)| r.had_video && !projects.iter().any(|p| &p.slug == *slug))
            .collect();
        gone.sort_by(|a, b| b.1.created_at.cmp(&a.1.created_at).then(a.0.cmp(b.0)));
        let missing: Vec<Value> = gone
            .iter()
            .map(|(slug, r)| {
                json!({
                    "slug": slug,
                    "title": if r.title.is_empty() { slug } else { &r.title },
                    "source_url": r.source_url.as_deref().and_then(https_only),
                    "published": state::publish_level(&st, slug, &[]) != PublishLevel::None,
                })
            })
            .collect();
        Ok(Json(json!({
            "videos": projects.iter().map(|p| video_json(p, &st, &all)).collect::<Vec<_>>(),
            "missing": missing,
            "running": running(cfg, &all, JobKind::makes_video),
            "errors": errors,
            "root": root,
        })))
    })
    .await
}

/// Per kind of job over its finished runs: how many, the successful ones' average time and
/// the total API cost.
fn stats(all: &[JobRecord]) -> Vec<Value> {
    [JobKind::Generate, JobKind::Showcase, JobKind::Scout]
        .iter()
        .filter_map(|kind| {
            let finished: Vec<&JobRecord> = all
                .iter()
                .filter(|j| j.kind == *kind && j.state != "running" && j.state != "stopped")
                .collect();
            if finished.is_empty() {
                return None;
            }
            let times: Vec<u64> = finished
                .iter()
                .filter(|j| j.state == "done")
                .filter_map(|j| jobs::metrics(j).duration_secs)
                .collect();
            let cost: f64 = finished.iter().filter_map(|j| jobs::metrics(j).cost_usd).sum();
            Some(json!({
                "kind": kind.as_str(),
                "runs": finished.len(),
                "successful": times.len(),
                "average_secs": (!times.is_empty()).then(|| times.iter().sum::<u64>() / times.len() as u64),
                "cost_usd": cost,
            }))
        })
        .collect()
}

pub async fn jobs(State(cfg): State<Arc<Config>>) -> Answer {
    blocking(cfg, |cfg| {
        let all = all_jobs(cfg);
        let projects = videos::list_projects(&cfg.videos_root()).0;
        let title = |j: &JobRecord| -> Option<String> {
            if !j.kind.makes_video() || j.state != "done" {
                return None;
            }
            let until = jobs::ended_time(j).map(|t| t + Duration::from_secs(5));
            videos::project_between(&projects, &j.key, jobs::started_time(j)?, until)
                .map(|p| p.title.clone())
        };
        let rows: Vec<Value> = all
            .iter()
            .take(JOBS_SHOWN)
            .map(|j| job_json(cfg, j, title(j).as_ref()))
            .collect();
        Ok(Json(
            json!({"jobs": rows, "total": all.len(), "stats": stats(&all)}),
        ))
    })
    .await
}

pub async fn job_status(State(cfg): State<Arc<Config>>, Url(id): Url<String>) -> Answer {
    blocking(cfg, move |cfg| {
        let job = jobs::get(&cfg.jobs_dir(), &id).ok_or_else(|| not_found("No such job"))?;
        Ok(Json(json!({
            "state": job.state,
            "line": jobs::status_line(&cfg.jobs_dir(), &id),
            "progress": progress_json(cfg, &job),
        })))
    })
    .await
}

/// A rendered log as blocks: what the agent said and its closing summary as markdown,
/// every other run of lines as plain text.
fn log_blocks(text: &str) -> Vec<Value> {
    fn flush(out: &mut Vec<Value>, lines: &mut Vec<&str>) {
        if !lines.is_empty() {
            out.push(json!({"kind": "lines", "text": lines.join("\n")}));
            lines.clear();
        }
    }
    let lines: Vec<&str> = text.lines().collect();
    let blank = |i: usize| lines.get(i).is_some_and(|l| l.trim().is_empty());
    let (mut out, mut plain, mut i) = (Vec::new(), Vec::new(), 0);
    while i < lines.len() {
        let line = lines[i];
        if line == logfmt::CLAUDE_LABEL || line == logfmt::RESULT_LABEL {
            flush(&mut out, &mut plain);
            // The block runs to two blank lines in a row, or the end of the log.
            let mut end = i + 1;
            while end < lines.len() && !(blank(end) && blank(end + 1)) {
                end += 1;
            }
            let label = if line == logfmt::RESULT_LABEL {
                "result"
            } else {
                "agent"
            };
            out.push(json!({"kind": label, "text": lines[i + 1..end].join("\n")}));
            i = end;
        } else if line.trim().is_empty() {
            flush(&mut out, &mut plain);
        } else {
            plain.push(line);
        }
        i += 1;
    }
    flush(&mut out, &mut plain);
    out
}

pub async fn job_log(State(cfg): State<Arc<Config>>, Url(id): Url<String>) -> Answer {
    blocking(cfg, move |cfg| {
        let dir = cfg.jobs_dir();
        let job = jobs::get(&dir, &id).ok_or_else(|| not_found("No such job"))?;
        let text = jobs::log_view(&dir, &id).unwrap_or_default();
        Ok(Json(json!({
            "running": job.state == "running",
            "text": text,
            "blocks": log_blocks(&text),
        })))
    })
    .await
}

pub async fn settings(State(cfg): State<Arc<Config>>) -> Answer {
    blocking(cfg, |cfg| {
        let s = crate::settings::load(&cfg.home);
        let engine = skills::engine(&cfg.user_home);
        let installers: Vec<&str> = skills::INSTALLERS
            .into_iter()
            .filter(|c| installed_program(c).is_some())
            .collect();
        let has = |name: &str| engine.as_ref().is_some_and(|e| e.has_skill(name));
        Ok(Json(json!({
            "cli": s.cli,
            "clis": CLIS,
            // The address itself is a secret and never leaves the server.
            "slack": s.slack_webhook.is_some(),
            "layout": current_layout(cfg),
            "layouts": layouts::LAYOUTS,
            "layouts_supported": layouts::supported(&cfg.engine_root()),
            "platforms": PLATFORMS.map(|(key, _, _)| key),
            "default_platforms": default_platforms(),
            "installers": installers,
            "packages_ready": skills::unprepared(&cfg.user_home).is_none(),
            "skills": [
                {"name": "video-scout", "repo": "video-scout", "installed": skills::scout_skill(&cfg.user_home).is_some()},
                {"name": "inspire-video", "repo": "inspire-video", "installed": has("inspire-video")},
                {"name": "inspire-showcase", "repo": "inspire-video", "installed": has("inspire-showcase")},
            ],
        })))
    })
    .await
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_log_splits_into_agent_text_and_plain_lines() {
        let text = "• Bash: ls\n\nClaude:\n**hi**\n\nmore\n\n\n• Read: x\nResult:\nall done\n\n\ncutroo-exit=0\n";
        let kinds: Vec<(String, String)> = log_blocks(text)
            .iter()
            .map(|b| {
                (
                    b["kind"].as_str().unwrap().into(),
                    b["text"].as_str().unwrap().into(),
                )
            })
            .collect();
        let want = [
            ("lines", "• Bash: ls"),
            ("agent", "**hi**\n\nmore"),
            ("lines", "• Read: x"),
            ("result", "all done"),
            ("lines", "cutroo-exit=0"),
        ];
        assert_eq!(kinds, want.map(|(a, b)| (a.to_string(), b.to_string())));
    }

    #[test]
    fn hashtags_get_one_hash_each() {
        assert_eq!(hashtags(&["a".into(), "#b".into(), " ".into()]), "#a #b");
    }
}

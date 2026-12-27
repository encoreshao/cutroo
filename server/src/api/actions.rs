//! What the user can do: start, stop and delete jobs, and approve, publish or delete videos.

use super::views::available_platforms;
use super::{blocking, done, not_found, Answer, Config, Msg, Refusal};
use crate::creator::jobs::{self, JobKind};
use crate::creator::videos::{self, VideoProject};
use crate::creator::{
    default_platforms, layouts, normalize_source_url, parse_platforms, skills, spawn, state,
    valid_source_url, VideoOptions, PLATFORMS,
};
use axum::extract::{Path as Url, State};
use axum::Json;
use serde::Deserialize;
use serde_json::json;
use std::path::Path;
use std::sync::Arc;

/// What a search looks for when the topic is left empty.
const OPEN_SCOUT_QUERY: &str =
    "topic-free discovery: a few of the most worthwhile recent public talks and interviews";

fn refuse(message: &'static str) -> Refusal {
    Msg::new(message).into()
}

fn detail(message: &'static str) -> impl Fn(String) -> Refusal {
    move |e| Msg::new(message).with("detail", e).into()
}

fn actions_allowed(cfg: &Config) -> Result<(), Refusal> {
    if cfg.allow_actions {
        Ok(())
    } else {
        Err(refuse("This server does not start agent jobs"))
    }
}

/// The picked platforms; the default when the request names none at all.
fn picked(platforms: Option<Vec<String>>) -> Result<Vec<String>, Refusal> {
    match platforms {
        None => Ok(default_platforms()),
        Some(p) => {
            parse_platforms(&p).map_err(|_| refuse("Nothing started: pick at least one platform"))
        }
    }
}

fn not_already_running(cfg: &Config, kind: JobKind, url: &str) -> Result<(), Refusal> {
    if jobs::running(&jobs::list_jobs(&cfg.jobs_dir()), kind, url).is_some() {
        return Err(refuse("A job for this video is already running"));
    }
    Ok(())
}

#[derive(Deserialize)]
pub struct Generate {
    url: String,
    #[serde(default)]
    rights: bool,
    platforms: Option<Vec<String>>,
}

pub async fn generate(State(cfg): State<Arc<Config>>, Json(b): Json<Generate>) -> Answer {
    blocking(cfg, move |cfg| {
        if !b.rights {
            return Err(refuse(
                "Nothing started: tick \"I own this video or have permission to reuse it\" first",
            ));
        }
        let url = valid_source_url(&normalize_source_url(&b.url)).map_err(|e| {
            if b.url.contains('&') {
                refuse("Nothing started: remove the parameters after the video id from the link (for example &list= or &t=)")
            } else {
                detail("Nothing started: {detail}")(e)
            }
        })?;
        let options = VideoOptions {
            platforms: picked(b.platforms)?,
            layout: state::load(&cfg.state_path()).video_layout,
            ..VideoOptions::default()
        };
        not_already_running(cfg, JobKind::Generate, &url)?;
        actions_allowed(cfg)?;
        spawn::start_generate(&cfg.jobs_dir(), &cfg.user_home, &url, true, &options)
            .map_err(detail("Could not start the job: {detail}"))?;
        done(Msg::new(
            "Started generating the video. It appears under Videos when it is ready.",
        ))
    })
    .await
}

#[derive(Deserialize)]
pub struct Showcase {
    #[serde(default)]
    url: String,
    #[serde(default)]
    folder: String,
    #[serde(default)]
    rights: bool,
    platforms: Option<Vec<String>>,
    voice: Option<String>,
    #[serde(default)]
    template: String,
}

pub async fn showcase(State(cfg): State<Arc<Config>>, Json(b): Json<Showcase>) -> Answer {
    blocking(cfg, move |cfg| {
        if !b.rights {
            return Err(refuse(
                "Nothing started: tick \"I own this project or have permission to make a video about it\" first",
            ));
        }
        let (link, folder) = (b.url.trim(), b.folder.trim());
        if link.is_empty() && folder.is_empty() {
            return Err(refuse(
                "Nothing started: give a website or repository link, a screenshots folder, or both",
            ));
        }
        let url = (!link.is_empty())
            .then(|| valid_source_url(link))
            .transpose()
            .map_err(detail("Nothing started: {detail}"))?;
        let platforms = picked(b.platforms)?;
        if let Some(u) = &url {
            not_already_running(cfg, JobKind::Showcase, u)?;
        }
        actions_allowed(cfg)?;
        spawn::start_showcase(
            &cfg.jobs_dir(),
            &cfg.user_home,
            url.as_deref(),
            (!folder.is_empty()).then_some(folder),
            &platforms,
            b.voice.as_deref().unwrap_or("none"),
            &b.template,
            true,
        )
        .map_err(detail("Could not start the job: {detail}"))?;
        done(Msg::new(
            "Started the showcase video. It appears under Videos when it is ready.",
        ))
    })
    .await
}

#[derive(Deserialize)]
pub struct Scout {
    #[serde(default)]
    query: String,
}

pub async fn scout(State(cfg): State<Arc<Config>>, Json(b): Json<Scout>) -> Answer {
    blocking(cfg, move |cfg| {
        actions_allowed(cfg)?;
        let query = match b.query.trim() {
            "" => OPEN_SCOUT_QUERY,
            q => q,
        };
        spawn::start_scout(&cfg.jobs_dir(), &cfg.user_home, query)
            .map_err(detail("Could not start the job: {detail}"))?;
        done(Msg::new(
            "Started looking for videos. The results appear here when the run finishes.",
        ))
    })
    .await
}

pub async fn stop_job(State(cfg): State<Arc<Config>>, Url(id): Url<String>) -> Answer {
    blocking(cfg, move |cfg| {
        jobs::stop(&cfg.jobs_dir(), &id).map_err(detail("Could not stop the job: {detail}"))?;
        done(Msg::new("Job stopped"))
    })
    .await
}

pub async fn retry_job(State(cfg): State<Arc<Config>>, Url(id): Url<String>) -> Answer {
    blocking(cfg, move |cfg| {
        actions_allowed(cfg)?;
        spawn::retry_generate(&cfg.jobs_dir(), &cfg.user_home, &id)
            .map_err(detail("Could not retry the job: {detail}"))?;
        done(Msg::new(
            "Retrying the video. Steps that already finished are reused.",
        ))
    })
    .await
}

pub async fn delete_job(State(cfg): State<Arc<Config>>, Url(id): Url<String>) -> Answer {
    blocking(cfg, move |cfg| {
        jobs::delete(&cfg.jobs_dir(), &id).map_err(detail("Could not delete the job: {detail}"))?;
        done(Msg::new("Job deleted"))
    })
    .await
}

pub async fn clear_jobs(State(cfg): State<Arc<Config>>) -> Answer {
    blocking(cfg, |cfg| {
        let n = jobs::delete_finished(&cfg.jobs_dir());
        done(Msg::new("Deleted {count} finished jobs").with("count", n))
    })
    .await
}

fn find(cfg: &Config, slug: &str) -> Result<VideoProject, Refusal> {
    videos::list_projects(&cfg.videos_root())
        .0
        .into_iter()
        .find(|p| p.slug == slug)
        .ok_or_else(|| not_found("No such video"))
}

#[derive(Deserialize)]
pub struct Approve {
    on: bool,
}

pub async fn approve(
    State(cfg): State<Arc<Config>>,
    Url(slug): Url<String>,
    Json(b): Json<Approve>,
) -> Answer {
    blocking(cfg, move |cfg| {
        find(cfg, &slug)?;
        state::set_approved(&cfg.state_path(), &slug, b.on)
            .map_err(detail("Could not save: {detail}"))?;
        done(Msg::new(if b.on {
            "Video approved"
        } else {
            "Approval removed"
        }))
    })
    .await
}

/// `platform` left out marks every platform the video has text for.
#[derive(Deserialize)]
pub struct Published {
    platform: Option<String>,
    on: bool,
}

pub async fn published(
    State(cfg): State<Arc<Config>>,
    Url(slug): Url<String>,
    Json(b): Json<Published>,
) -> Answer {
    blocking(cfg, move |cfg| {
        let project = find(cfg, &slug)?;
        let every: Vec<&str> = PLATFORMS.iter().map(|(key, _, _)| *key).collect();
        let saved = match b.platform.as_deref() {
            Some(p) if every.contains(&p) => {
                state::set_published(&cfg.state_path(), &slug, p, b.on)
            }
            Some(_) => return Err(refuse("Unknown platform")),
            None => {
                let mut platforms = available_platforms(&project);
                // A video with no publish text is marked on every platform.
                if platforms.is_empty() {
                    platforms = every;
                }
                state::set_published_all(&cfg.state_path(), &slug, &platforms, b.on)
            }
        };
        saved.map_err(detail("Could not save: {detail}"))?;
        done(Msg::new(if b.on {
            "Marked as published"
        } else {
            "Marked as not published"
        }))
    })
    .await
}

/// Delete a video's files and its record; for a video whose files are already gone, just
/// the record. Refused while a job is still making it.
pub async fn delete_video(State(cfg): State<Arc<Config>>, Url(slug): Url<String>) -> Answer {
    blocking(cfg, move |cfg| {
        let st = state::load(&cfg.state_path());
        let record = st.records.get(&slug);
        let source = match (find(cfg, &slug), record) {
            (Ok(p), _) => p.source_url,
            (Err(_), Some(r)) => r.source_url.clone(),
            (Err(e), None) => return Err(e),
        };
        if let Some(url) = source.and_then(|u| valid_source_url(&u).ok()) {
            let all = jobs::list_jobs(&cfg.jobs_dir());
            if [JobKind::Generate, JobKind::Showcase]
                .iter()
                .any(|k| jobs::running(&all, *k, &url).is_some())
            {
                return Err(refuse(
                    "A job is still running for this video; stop it first",
                ));
            }
        }
        let failed = "Could not delete the video: {detail}";
        let removed =
            videos::delete_project_files(&cfg.user_home, &slug).map_err(detail(failed))?;
        state::forget(&cfg.state_path(), &slug).map_err(detail(failed))?;
        done(Msg::new(if removed.is_empty() {
            "Record removed"
        } else {
            "Video deleted"
        }))
    })
    .await
}

#[cfg(target_os = "macos")]
fn reveal(path: &Path) -> Result<(), String> {
    let status = std::process::Command::new("/usr/bin/open")
        .arg("-R")
        .arg(path)
        .status()
        .map_err(|e| e.to_string())?;
    status
        .success()
        .then_some(())
        .ok_or_else(|| format!("open exited with {status}"))
}

#[cfg(not(target_os = "macos"))]
fn reveal(_path: &Path) -> Result<(), String> {
    Err("this needs a Mac".to_string())
}

/// Show a video's file in Finder. The path comes from the listed project, never from the
/// request.
pub async fn open_folder(State(cfg): State<Arc<Config>>, Url(slug): Url<String>) -> Answer {
    blocking(cfg, move |cfg| {
        let p = find(cfg, &slug)?;
        if !cfg.allow_actions {
            return Err(refuse("This server cannot open folders"));
        }
        let target = p
            .mp4
            .or(p.cover)
            .ok_or_else(|| refuse("Nothing to open yet"))?;
        reveal(&target).map_err(detail("Could not open the folder: {detail}"))?;
        done(Msg::new("Opened in Finder"))
    })
    .await
}

/// The Mac's own folder dialog; `path` is null when the user cancels.
pub async fn pick_folder(State(cfg): State<Arc<Config>>) -> Answer {
    blocking(cfg, |cfg| {
        if !cfg.allow_actions || !cfg!(target_os = "macos") {
            return Err(refuse("This server cannot open folders"));
        }
        let out = std::process::Command::new("/usr/bin/osascript")
            .args(["-e", "POSIX path of (choose folder)"])
            .output()
            .map_err(|e| detail("Could not open the folder: {detail}")(e.to_string()))?;
        let path = String::from_utf8_lossy(&out.stdout).trim().to_string();
        Ok(Json(
            json!({"path": (out.status.success() && !path.is_empty()).then_some(path)}),
        ))
    })
    .await
}

#[derive(Deserialize)]
pub struct SaveSettings {
    layout: Option<String>,
    cli: Option<String>,
    /// Empty turns Slack off; left out, it stays as it is.
    slack_webhook: Option<String>,
}

pub async fn settings(State(cfg): State<Arc<Config>>, Json(b): Json<SaveSettings>) -> Answer {
    blocking(cfg, move |cfg| {
        let failed = "Could not save: {detail}";
        let layout = b
            .layout
            .as_deref()
            .map(layouts::resolve)
            .transpose()
            .map_err(|_| refuse("Unknown video layout"))?;
        crate::settings::update(&cfg.home, b.cli.as_deref(), b.slack_webhook.as_deref())
            .map_err(detail(failed))?;
        if let Some(layout) = layout {
            state::set_video_layout(&cfg.state_path(), layout.as_deref())
                .map_err(detail(failed))?;
        }
        done(Msg::new("Settings saved"))
    })
    .await
}

/// `cli` may be left out when only the skills' packages are missing.
#[derive(Deserialize)]
pub struct InstallSkills {
    #[serde(default)]
    cli: String,
}

/// Answers when the install is over, which takes about as long as the download.
pub async fn install_skills(
    State(cfg): State<Arc<Config>>,
    Json(b): Json<InstallSkills>,
) -> Answer {
    static INSTALLING: std::sync::Mutex<()> = std::sync::Mutex::new(());
    blocking(cfg, move |cfg| {
        if !skills::missing_repos(&cfg.user_home).is_empty()
            && !skills::INSTALLERS.contains(&b.cli.as_str())
        {
            return Err(refuse("Skills can be installed in Claude Code or Codex"));
        }
        actions_allowed(cfg)?;
        let _guard = match INSTALLING.try_lock() {
            Err(std::sync::TryLockError::WouldBlock) => {
                return Err(refuse("The skills are already being installed"))
            }
            Err(std::sync::TryLockError::Poisoned(e)) => e.into_inner(),
            Ok(g) => g,
        };
        skills::install(&cfg.user_home, &b.cli)
            .map_err(detail("Could not install the skills: {detail}"))?;
        done(Msg::new("Skills installed"))
    })
    .await
}

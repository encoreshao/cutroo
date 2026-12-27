//! The HTTP API. Every answer is data; messages are English keys with parameters that
//! the frontend translates.

mod actions;
mod guard;
mod media;
mod views;

use crate::creator::{jobs, scout, skills, spawn, state, videos};
use axum::extract::{FromRef, State};
use axum::http::StatusCode;
use axum::response::{IntoResponse, Response};
use axum::routing::{delete, get, post};
use axum::{middleware, Json, Router};
use serde_json::{json, Map, Value};
use std::path::PathBuf;
use std::sync::Arc;
use tower_http::services::{ServeDir, ServeFile};

/// Everything a request needs to know about this server.
#[derive(Debug, Clone)]
pub struct Config {
    /// Cutroo's own folder.
    pub home: PathBuf,
    /// The user's home, where the skills keep their files.
    pub user_home: PathBuf,
    /// The built frontend.
    pub web_dir: PathBuf,
    pub port: u16,
    /// The Vite dev server's origin, in development.
    pub dev_origin: Option<String>,
    /// Whether this server may start agents, open Finder and show dialogs.
    pub allow_actions: bool,
    /// Every write must carry it (`x-cutroo-token`); a new one for each run.
    pub token: String,
}

impl Config {
    fn jobs_dir(&self) -> PathBuf {
        jobs::jobs_dir(&self.home)
    }
    fn state_path(&self) -> PathBuf {
        state::state_path(&self.home)
    }
    fn videos_root(&self) -> PathBuf {
        videos::videos_root(&self.user_home)
    }
    fn scout_root(&self) -> PathBuf {
        scout::scout_root(&self.user_home)
    }
    /// Where the installed inspire-video keeps its code; the data folder when it is not
    /// installed, which then holds none.
    fn engine_root(&self) -> PathBuf {
        skills::engine(&self.user_home)
            .map_or_else(|| spawn::generate_dir(&self.user_home), |e| e.root)
    }
}

#[derive(Clone)]
pub struct App(Arc<Config>);

impl FromRef<App> for Arc<Config> {
    fn from_ref(app: &App) -> Self {
        app.0.clone()
    }
}

/// A message for the user: an English key and its parameters.
#[derive(Debug, Clone, PartialEq)]
pub struct Msg {
    message: &'static str,
    params: Map<String, Value>,
}

impl Msg {
    fn new(message: &'static str) -> Self {
        Self {
            message,
            params: Map::new(),
        }
    }
    fn with(mut self, key: &str, value: impl Into<Value>) -> Self {
        self.params.insert(key.to_string(), value.into());
        self
    }
    fn json(&self) -> Value {
        json!({"message": self.message, "params": self.params})
    }
}

/// A refusal: its status and what to tell the user.
#[derive(Debug)]
pub struct Refusal(StatusCode, Msg);

impl From<Msg> for Refusal {
    fn from(m: Msg) -> Self {
        Refusal(StatusCode::BAD_REQUEST, m)
    }
}

impl IntoResponse for Refusal {
    fn into_response(self) -> Response {
        (self.0, Json(json!({"error": self.1.json()}))).into_response()
    }
}

fn not_found(message: &'static str) -> Refusal {
    Refusal(StatusCode::NOT_FOUND, Msg::new(message))
}

type Answer = Result<Json<Value>, Refusal>;

fn done(m: Msg) -> Answer {
    let mut v = m.json();
    v["ok"] = true.into();
    Ok(Json(v))
}

/// Run `f` off the async threads: everything here reads files or waits for processes.
async fn blocking<T, F>(cfg: Arc<Config>, f: F) -> Result<T, Refusal>
where
    T: Send + 'static,
    F: FnOnce(&Config) -> Result<T, Refusal> + Send + 'static,
{
    tokio::task::spawn_blocking(move || f(&cfg))
        .await
        .unwrap_or_else(|_| {
            Err(Refusal(
                StatusCode::INTERNAL_SERVER_ERROR,
                Msg::new("Something went wrong"),
            ))
        })
}

async fn session(State(cfg): State<Arc<Config>>) -> Json<Value> {
    Json(json!({"token": cfg.token, "version": env!("CARGO_PKG_VERSION")}))
}

pub fn router(config: Config) -> Router {
    let app = App(Arc::new(config));
    let web =
        ServeDir::new(&app.0.web_dir).fallback(ServeFile::new(app.0.web_dir.join("index.html")));
    let api = Router::new()
        .route("/session", get(session))
        .route("/discover", get(views::discover))
        .route("/library", get(views::library))
        .route("/showcase", get(views::showcase).post(actions::showcase))
        .route("/videos", get(views::videos))
        .route("/jobs", get(views::jobs).delete(actions::clear_jobs))
        .route("/jobs/:id", delete(actions::delete_job))
        .route("/jobs/:id/log", get(views::job_log))
        .route("/jobs/:id/status", get(views::job_status))
        .route("/jobs/:id/stop", post(actions::stop_job))
        .route("/jobs/:id/retry", post(actions::retry_job))
        .route("/settings", get(views::settings).post(actions::settings))
        .route("/skills/install", post(actions::install_skills))
        .route("/scout", post(actions::scout))
        .route("/generate", post(actions::generate))
        .route("/pick-folder", post(actions::pick_folder))
        .route("/videos/:slug", delete(actions::delete_video))
        .route("/videos/:slug/approve", post(actions::approve))
        .route("/videos/:slug/published", post(actions::published))
        .route("/videos/:slug/folder", post(actions::open_folder))
        .route("/media/:slug/:file", get(media::video_file))
        .route("/templates/:id/:kind", get(media::template_file))
        .fallback(|| async { not_found("Not found") });
    Router::new()
        .nest("/api", api)
        .fallback_service(web)
        .layer(middleware::from_fn_with_state(app.clone(), guard::check))
        .with_state(app)
}

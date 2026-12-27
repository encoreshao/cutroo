use axum::body::Body;
use axum::http::{Request, StatusCode};
use cutroo::api::{router, Config};
use http_body_util::BodyExt;
use serde_json::{json, Value};
use std::path::PathBuf;
use tower::ServiceExt;

const HOST: &str = "127.0.0.1:7788";

struct Fx {
    d: tempfile::TempDir,
}

struct Res {
    status: StatusCode,
    headers: axum::http::HeaderMap,
    body: Vec<u8>,
}

impl Res {
    fn json(&self) -> Value {
        serde_json::from_slice(&self.body).unwrap_or(Value::Null)
    }
    fn error(&self) -> String {
        self.json()["error"]["message"]
            .as_str()
            .unwrap_or("")
            .to_string()
    }
}

impl Fx {
    fn new() -> Self {
        Fx {
            d: tempfile::tempdir().unwrap(),
        }
    }
    fn user(&self) -> PathBuf {
        self.d.path().join("user")
    }
    fn home(&self) -> PathBuf {
        self.d.path().join("home")
    }
    async fn send(&self, req: Request<Body>) -> Res {
        let web_dir = self.d.path().join("web");
        write(&web_dir.join("index.html"), "<title>Cutroo</title>");
        let app = router(Config {
            home: self.home(),
            user_home: self.user(),
            web_dir,
            port: 7788,
            dev_origin: Some("http://localhost:5173".into()),
            allow_actions: false,
            token: "tok".into(),
        });
        let res = app.oneshot(req).await.unwrap();
        let (status, headers) = (res.status(), res.headers().clone());
        let body = res.into_body().collect().await.unwrap().to_bytes().to_vec();
        Res {
            status,
            headers,
            body,
        }
    }
    async fn get(&self, path: &str) -> Res {
        self.send(req("GET", path, &[("host", HOST)], None)).await
    }
    async fn range(&self, path: &str, range: &str) -> Res {
        self.send(req("GET", path, &[("host", HOST), ("range", range)], None))
            .await
    }
    async fn write(&self, method: &str, path: &str, body: Value) -> Res {
        self.send(req(
            method,
            path,
            &[("host", HOST), ("x-cutroo-token", "tok")],
            Some(body),
        ))
        .await
    }
    async fn post(&self, path: &str, body: Value) -> Res {
        self.write("POST", path, body).await
    }
    fn project(&self, slug: &str) -> PathBuf {
        let dir = self.user().join(".inspire-video/output/final").join(slug);
        write(&dir.join(format!("{slug}.mp4")), &"v".repeat(100));
        write(&dir.join("cover.png"), "png");
        write(
            &dir.join("project.json"),
            &json!({"title": "A talk", "source_url": "https://x.io/a",
                "publish": {"wechat": {"title": "T", "caption": "C", "hashtags": ["one"]},
                               "douyin": {"title": "D", "caption": "E", "hashtags": []}}})
            .to_string(),
        );
        dir
    }
    fn running_job(&self, kind: &str, key: &str) {
        let id = "20261105T000001-live0001";
        let rec = json!({"id": id, "kind": kind, "key": key, "state": "running",
            "pid": std::process::id(), "started_at": "2026-11-05T00:00:00Z"});
        write(
            &self.home().join(format!("jobs/{id}.json")),
            &rec.to_string(),
        );
        write(&self.home().join(format!("jobs/{id}.log")), "");
    }
}

fn write(path: &std::path::Path, text: &str) {
    std::fs::create_dir_all(path.parent().unwrap()).unwrap();
    std::fs::write(path, text).unwrap();
}

fn req(method: &str, path: &str, headers: &[(&str, &str)], body: Option<Value>) -> Request<Body> {
    let mut b = Request::builder().method(method).uri(path);
    for (k, v) in headers {
        b = b.header(*k, *v);
    }
    match body {
        Some(v) => b
            .header("content-type", "application/json")
            .body(Body::from(v.to_string())),
        None => b.body(Body::empty()),
    }
    .unwrap()
}

/// Method, headers, whether it is let through.
type Case<'a> = (&'a str, Vec<(&'a str, &'a str)>, bool);

#[tokio::test]
async fn only_our_own_pages_can_read_or_write() {
    let fx = Fx::new();
    let ok = ("host", HOST);
    let tok = ("x-cutroo-token", "tok");
    let cases: Vec<Case> = vec![
        ("GET", vec![ok], true),
        ("GET", vec![("host", "localhost:7788")], true),
        ("GET", vec![("host", "evil.example:7788")], false),
        ("GET", vec![("host", "127.0.0.1:9999")], false),
        ("GET", vec![], false),
        ("GET", vec![ok, ("sec-fetch-site", "cross-site")], false),
        ("DELETE", vec![ok, tok], true),
        (
            "DELETE",
            vec![ok, tok, ("origin", "http://127.0.0.1:7788")],
            true,
        ),
        (
            "DELETE",
            vec![ok, tok, ("origin", "http://localhost:5173")],
            true,
        ),
        (
            "DELETE",
            vec![ok, tok, ("origin", "https://evil.example")],
            false,
        ),
        ("DELETE", vec![ok, tok, ("origin", "null")], false),
        ("DELETE", vec![ok], false),
        ("DELETE", vec![ok, ("x-cutroo-token", "nope")], false),
    ];
    for (method, headers, allowed) in cases {
        let r = fx.send(req(method, "/api/jobs", &headers, None)).await;
        let want = if allowed {
            StatusCode::OK
        } else {
            StatusCode::FORBIDDEN
        };
        assert_eq!(r.status, want, "{method} {headers:?}");
    }
}

#[tokio::test]
async fn every_tab_answers_with_nothing_installed() {
    let fx = Fx::new();
    for tab in [
        "session", "discover", "library", "showcase", "videos", "jobs", "settings",
    ] {
        let r = fx.get(&format!("/api/{tab}")).await;
        assert_eq!(r.status, StatusCode::OK, "{tab}");
        assert!(r.json().is_object(), "{tab}");
    }
    assert_eq!(fx.get("/api/discover").await.json()["skills_missing"], true);
    assert_eq!(fx.get("/api/nope").await.status, StatusCode::NOT_FOUND);
    // Any other address is the app itself, so a reload on a tab works.
    let r = fx.get("/videos").await;
    assert!(String::from_utf8_lossy(&r.body).contains("Cutroo"));
}

#[tokio::test]
async fn generate_checks_rights_platforms_and_the_link_before_anything_starts() {
    let fx = Fx::new();
    let link = "https://www.youtube.com/watch?v=abc&t=4s";
    for (body, want) in [
        (json!({"url": link}), "tick"),
        (
            json!({"url": link, "rights": true, "platforms": []}),
            "pick at least one platform",
        ),
        (json!({"url": "http://x.io/a", "rights": true}), "{detail}"),
        (
            json!({"url": "https://x.io/$(id)", "rights": true}),
            "{detail}",
        ),
        // A share link is cleaned, so it gets as far as the server's own switch.
        (
            json!({"url": link, "rights": true}),
            "does not start agent jobs",
        ),
    ] {
        let r = fx.post("/api/generate", body.clone()).await;
        assert_eq!(r.status, StatusCode::BAD_REQUEST, "{body}");
        assert!(r.error().contains(want), "{body}: {}", r.error());
    }
    fx.running_job("generate", "https://www.youtube.com/watch?v=abc");
    let r = fx
        .post("/api/generate", json!({"url": link, "rights": true}))
        .await;
    assert!(r.error().contains("already running"), "{}", r.error());
}

#[tokio::test]
async fn showcase_needs_rights_and_a_link_or_a_folder() {
    let fx = Fx::new();
    for (body, want) in [
        (json!({"url": "https://x.io"}), "tick"),
        (
            json!({"rights": true, "url": " "}),
            "a screenshots folder, or both",
        ),
        (
            json!({"rights": true, "url": "https://x.io", "platforms": ["nope"]}),
            "platform",
        ),
        (
            json!({"rights": true, "url": "https://x.io"}),
            "does not start agent jobs",
        ),
    ] {
        let r = fx.post("/api/showcase", body.clone()).await;
        assert!(r.error().contains(want), "{body}: {}", r.error());
    }
    assert!(!fx.home().join("jobs").exists());
}

#[tokio::test]
async fn media_is_served_whole_or_in_ranges_and_never_from_elsewhere() {
    let fx = Fx::new();
    let dir = fx.project("demo");
    let url = "/api/media/demo/demo.mp4";
    let r = fx.get(url).await;
    assert_eq!((r.status, r.body.len()), (StatusCode::OK, 100));
    assert_eq!(r.headers["content-type"], "video/mp4");
    for (range, want, len) in [
        ("bytes=10-19", "bytes 10-19/100", 10),
        ("bytes=90-", "bytes 90-99/100", 10),
        ("bytes=-5", "bytes 95-99/100", 5),
        ("bytes=50-500", "bytes 50-99/100", 50),
    ] {
        let r = fx.range(url, range).await;
        assert_eq!(
            (r.status, r.body.len()),
            (StatusCode::PARTIAL_CONTENT, len),
            "{range}"
        );
        assert_eq!(r.headers["content-range"], want);
    }
    for bad in [
        "bytes=100-",
        "bytes=9-3",
        "bytes=0-1,3-4",
        "items=0-1",
        "bytes=-0",
        "x",
    ] {
        assert_eq!(
            fx.range(url, bad).await.status,
            StatusCode::RANGE_NOT_SATISFIABLE,
            "{bad}"
        );
    }
    write(&fx.user().join(".inspire-video/output/secret.mp4"), "s");
    for path in [
        "/api/media/demo/project.json",
        "/api/media/demo/..%2F..%2Fsecret.mp4",
        "/api/media/..%2Fx/demo.mp4",
        "/api/media/nope/demo.mp4",
        "/api/templates/..%2F..%2Fx/cover",
    ] {
        assert_eq!(fx.get(path).await.status, StatusCode::NOT_FOUND, "{path}");
    }
    // A big file: whole is refused, an open range is cut to 8 MiB.
    let f = std::fs::File::create(dir.join("demo.mp4")).unwrap();
    f.set_len(65 * 1024 * 1024).unwrap();
    assert_eq!(fx.get(url).await.status, StatusCode::PAYLOAD_TOO_LARGE);
    assert_eq!(fx.range(url, "bytes=0-").await.body.len(), 8 * 1024 * 1024);
}

#[tokio::test]
async fn approving_and_publishing_show_on_the_video() {
    let fx = Fx::new();
    fx.project("demo");
    let status = || async { fx.get("/api/videos").await.json()["videos"][0]["status"].clone() };
    let v = fx.get("/api/videos").await.json()["videos"][0].clone();
    assert_eq!(
        (v["title"].as_str(), v["video"].as_str()),
        (Some("A talk"), Some("demo.mp4"))
    );
    assert_eq!(v["copies"][0]["hashtags"], "#one");
    assert_eq!(status().await, "ready");
    fx.post("/api/videos/demo/approve", json!({"on": true}))
        .await;
    assert_eq!(status().await, "approved");
    fx.post(
        "/api/videos/demo/published",
        json!({"platform": "wechat", "on": true}),
    )
    .await;
    assert_eq!(status().await, "partly");
    fx.post("/api/videos/demo/published", json!({"on": true}))
        .await;
    assert_eq!(status().await, "published");
    let r = fx
        .post(
            "/api/videos/demo/published",
            json!({"platform": "myspace", "on": true}),
        )
        .await;
    assert_eq!(r.error(), "Unknown platform");
    assert_eq!(
        fx.post("/api/videos/nope/approve", json!({"on": true}))
            .await
            .status,
        StatusCode::NOT_FOUND
    );
}

#[tokio::test]
async fn a_video_is_not_deleted_while_a_job_makes_it_and_its_record_outlives_its_files() {
    for kind in ["generate", "showcase"] {
        let fx = Fx::new();
        let dir = fx.project("demo");
        fx.running_job(kind, "https://x.io/a");
        let r = fx.write("DELETE", "/api/videos/demo", json!({})).await;
        assert!(r.error().contains("still running"), "{kind}: {}", r.error());
        assert!(dir.join("demo.mp4").exists());
    }
    let fx = Fx::new();
    let dir = fx.project("demo");
    fx.get("/api/videos").await;
    std::fs::remove_dir_all(&dir).unwrap();
    assert_eq!(
        fx.get("/api/videos").await.json()["missing"][0]["slug"],
        "demo"
    );
    let r = fx.write("DELETE", "/api/videos/demo", json!({})).await;
    assert_eq!(r.json()["message"], "Record removed");
    assert_eq!(fx.get("/api/videos").await.json()["missing"], json!([]));
    assert_eq!(
        fx.write("DELETE", "/api/videos/demo", json!({}))
            .await
            .status,
        StatusCode::NOT_FOUND
    );
}

#[tokio::test]
async fn settings_round_trip_without_ever_showing_the_webhook() {
    let fx = Fx::new();
    let hook = "https://hooks.slack.com/services/T0/B0/s3cret";
    let r = fx
        .post(
            "/api/settings",
            json!({"cli": "codex", "layout": "split", "slack_webhook": hook}),
        )
        .await;
    assert_eq!(r.status, StatusCode::OK);
    let r = fx.get("/api/settings").await;
    assert_eq!(
        (&r.json()["cli"], &r.json()["slack"]),
        (&json!("codex"), &json!(true))
    );
    assert!(!String::from_utf8_lossy(&r.body).contains("s3cret"));
    let r = fx
        .post("/api/settings", json!({"layout": "neon", "cli": "claude"}))
        .await;
    assert_eq!(r.error(), "Unknown video layout");
    assert_eq!(
        fx.get("/api/settings").await.json()["cli"],
        "codex",
        "nothing half saved"
    );
}

#[tokio::test]
async fn a_corrupt_state_file_is_reported_and_kept() {
    let fx = Fx::new();
    fx.project("demo");
    let state = fx.home().join("state.json");
    write(&state, "{broken");
    let r = fx.get("/api/videos").await.json();
    assert_eq!(r["videos"].as_array().unwrap().len(), 1);
    assert_eq!(r["errors"].as_array().unwrap().len(), 1);
    assert_eq!(
        fx.post("/api/videos/demo/approve", json!({"on": true}))
            .await
            .status,
        StatusCode::BAD_REQUEST
    );
    assert_eq!(std::fs::read_to_string(&state).unwrap(), "{broken");
}

#[tokio::test]
async fn a_jobs_log_status_and_deletion() {
    let fx = Fx::new();
    let id = "20261105T000009-done0009";
    let rec = json!({"id": id, "kind": "scout", "key": "teams", "state": "failed", "pid": 1,
        "started_at": "2026-11-05T00:00:00Z"});
    write(&fx.home().join(format!("jobs/{id}.json")), &rec.to_string());
    write(
        &fx.home().join(format!("jobs/{id}.log")),
        "boom\ncutroo-exit=1\n",
    );
    let log = fx.get(&format!("/api/jobs/{id}/log")).await.json();
    assert_eq!(log["running"], false);
    assert!(log["text"].as_str().unwrap().contains("boom"));
    assert_eq!(
        fx.get(&format!("/api/jobs/{id}/status")).await.json()["state"],
        "failed"
    );
    let list = fx.get("/api/jobs").await.json();
    assert_eq!(
        (&list["jobs"][0]["id"], &list["stats"][0]["runs"]),
        (&json!(id), &json!(1))
    );
    for bad in ["nope", "..%2Fx"] {
        assert_eq!(
            fx.get(&format!("/api/jobs/{bad}/log")).await.status,
            StatusCode::NOT_FOUND
        );
    }
    assert_eq!(
        fx.write("DELETE", &format!("/api/jobs/{id}"), json!({}))
            .await
            .status,
        StatusCode::OK
    );
    assert_eq!(fx.get("/api/jobs").await.json()["total"], 0);
}

#[tokio::test]
async fn skills_are_installed_only_by_a_known_cli_on_a_server_that_may_act() {
    let fx = Fx::new();
    let install = |cli: &'static str| fx.post("/api/skills/install", json!({ "cli": cli }));
    assert_eq!(
        install("cursor").await.error(),
        "Skills can be installed in Claude Code or Codex"
    );
    assert_eq!(
        install("codex").await.error(),
        "This server does not start agent jobs"
    );
    assert!(fx.get("/api/settings").await.json()["installers"].is_array());
}

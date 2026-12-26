//! `cutroo serve` and `cutroo import`.

use cutroo::creator::{jobs, notify};
use cutroo::support::slack;
use cutroo::{api, import, settings, DEFAULT_PORT};
use std::net::Ipv4Addr;
use std::path::PathBuf;
use std::process::ExitCode;
use std::time::Duration;

const USAGE: &str = "Usage:
  cutroo [serve] [--port N] [--web-dir DIR] [--dev-origin URL] [--no-actions]
  cutroo import [--from DIR]     copy LoopX's Creator history (default ~/.loopx)

Data lives in ~/.cutroo; set CUTROO_HOME to use another folder.";

/// How often finished jobs are looked for.
const NOTIFY_EVERY: Duration = Duration::from_secs(15);

fn main() -> ExitCode {
    let mut args: Vec<String> = std::env::args().skip(1).collect();
    let command = match args.first() {
        Some(a) if !a.starts_with('-') => args.remove(0),
        _ => "serve".to_string(),
    };
    if args.iter().any(|a| a == "-h" || a == "--help") {
        println!("{USAGE}");
        return ExitCode::SUCCESS;
    }
    let result = match command.as_str() {
        "serve" => serve(args),
        "import" => run_import(args),
        other => Err(format!("unknown command: {other}\n\n{USAGE}")),
    };
    match result {
        Ok(()) => ExitCode::SUCCESS,
        Err(e) => {
            eprintln!("cutroo: {e}");
            ExitCode::FAILURE
        }
    }
}

fn run_import(args: Vec<String>) -> Result<(), String> {
    let mut from = settings::user_home().join(".loopx");
    let mut args = args.into_iter();
    while let Some(a) = args.next() {
        match a.as_str() {
            "--from" => from = args.next().ok_or("--from needs a folder")?.into(),
            _ => return Err(format!("unknown option: {a}\n\n{USAGE}")),
        }
    }
    let to = settings::home_dir();
    let s = import::run(&from, &to)?;
    println!(
        "Copied {} jobs from {} to {}.",
        s.jobs,
        from.display(),
        to.display()
    );
    if s.marks {
        println!("Copied approvals, published marks and the video layout.");
    }
    if s.skipped > 0 {
        println!(
            "Left out {} jobs that are still running in LoopX.",
            s.skipped
        );
    }
    Ok(())
}

fn serve(args: Vec<String>) -> Result<(), String> {
    let mut config = api::Config {
        home: settings::home_dir(),
        user_home: settings::user_home(),
        web_dir: PathBuf::from(concat!(env!("CARGO_MANIFEST_DIR"), "/../web/dist")),
        port: DEFAULT_PORT,
        dev_origin: None,
        allow_actions: true,
        token: uuid::Uuid::new_v4().simple().to_string(),
    };
    let mut args = args.into_iter();
    while let Some(a) = args.next() {
        let mut value = || args.next().ok_or(format!("{a} needs a value"));
        match a.as_str() {
            "--port" => config.port = value()?.parse().map_err(|_| "--port needs a number")?,
            "--web-dir" => config.web_dir = value()?.into(),
            "--dev-origin" => config.dev_origin = Some(value()?),
            "--no-actions" => config.allow_actions = false,
            _ => return Err(format!("unknown option: {a}\n\n{USAGE}")),
        }
    }
    std::fs::create_dir_all(&config.home)
        .map_err(|e| format!("cannot create {}: {e}", config.home.display()))?;
    let runtime = tokio::runtime::Runtime::new().map_err(|e| e.to_string())?;
    runtime.block_on(async move {
        let port = config.port;
        let listener = tokio::net::TcpListener::bind((Ipv4Addr::LOCALHOST, port))
            .await
            .map_err(|e| format!("cannot listen on port {port}: {e} (try --port)"))?;
        // After the port is ours, so a second copy never sends the messages twice.
        start_notifier(&config);
        println!("Cutroo is running at http://127.0.0.1:{port}");
        axum::serve(listener, api::router(config))
            .with_graceful_shutdown(async {
                let _ = tokio::signal::ctrl_c().await;
            })
            .await
            .map_err(|e| e.to_string())
    })
}

/// One Slack message for every job that finishes. Without a webhook a finished job is only
/// remembered, so turning Slack on later never replays old ones.
fn start_notifier(config: &api::Config) {
    let (home, user_home) = (config.home.clone(), config.user_home.clone());
    std::thread::spawn(move || loop {
        notify::notify_finished(
            &jobs::jobs_dir(&home),
            &home.join("notified.json"),
            &user_home,
            &|report| match settings::load(&home).slack_webhook {
                Some(hook) => slack::send(&hook, report)
                    .inspect_err(|e| eprintln!("cutroo: Slack message not sent: {e}"))
                    .is_ok(),
                None => false,
            },
        );
        std::thread::sleep(NOTIFY_EVERY);
    });
}

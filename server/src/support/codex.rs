//! `codex exec` for an unattended job, inside our own sandbox.

use super::sandbox;
use serde_json::json;
use std::path::PathBuf;

/// Codex features a job does not get: apps, plugins, the user's hooks and the like.
const DISABLED_FEATURES: [&str; 8] = [
    "apps",
    "plugins",
    "multi_agent",
    "hooks",
    "image_generation",
    "browser_use",
    "computer_use",
    "goals",
];

/// Tells Codex something outside it is the sandbox; only used inside [`sandbox`].
const EXTERNAL_SANDBOX_FLAG: &str = "--dangerously-bypass-approvals-and-sandbox";

pub fn codex_home() -> PathBuf {
    match std::env::var_os("CODEX_HOME").filter(|v| !v.is_empty()) {
        Some(h) => PathBuf::from(h),
        None => PathBuf::from(std::env::var_os("HOME").unwrap_or_default()).join(".codex"),
    }
}

/// A job that may write in `roots` except `read_only`, without the user's Codex
/// settings; `extra` goes before the prompt. Falls back to Codex's own sandbox where
/// ours is not available.
pub fn job_command(
    prompt: &str,
    roots: &[PathBuf],
    read_only: &[PathBuf],
    extra: &[String],
) -> Vec<String> {
    let program = super::cli::resolved_program("codex");
    let argv = |sandbox: Vec<String>| {
        let mut argv = vec![program.clone(), "exec".into()];
        argv.extend(sandbox);
        argv.extend(
            [
                "--ignore-user-config",
                "--ignore-rules",
                "--skip-git-repo-check",
                "-c",
                "shell_environment_policy.inherit=all",
                "-c",
                "allow_login_shell=false",
            ]
            .map(String::from),
        );
        for feature in DISABLED_FEATURES {
            argv.extend(["--disable".to_string(), feature.to_string()]);
        }
        argv.extend(extra.iter().cloned());
        argv.push(prompt.to_string());
        argv
    };
    let mut writable = roots.to_vec();
    writable.push(codex_home());
    let wrapped = sandbox::wrap_job(
        argv(vec![EXTERNAL_SANDBOX_FLAG.into()]),
        &writable,
        read_only,
    );
    if wrapped[0] == sandbox::SANDBOX_EXEC {
        return wrapped;
    }
    argv(own_sandbox_args(roots))
}

fn own_sandbox_args(roots: &[PathBuf]) -> Vec<String> {
    let mut args = [
        "--sandbox",
        "workspace-write",
        "-c",
        "approval_policy=never",
        "-c",
        "sandbox_workspace_write.network_access=true",
    ]
    .map(String::from)
    .to_vec();
    if !roots.is_empty() {
        args.push("-c".into());
        args.push(format!(
            "sandbox_workspace_write.writable_roots={}",
            json!(roots)
        ));
    }
    args
}

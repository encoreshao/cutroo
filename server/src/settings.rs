//! Cutroo's own folder and `settings.json`: the AI CLI jobs run on and the Slack webhook.

use crate::support::{cli::CLIS, fsio, slack};
use serde_json::{Map, Value};
use std::path::{Path, PathBuf};

#[derive(Debug, Clone, PartialEq)]
pub struct Settings {
    pub cli: String,
    pub slack_webhook: Option<String>,
}

/// `CUTROO_HOME`, else `~/.cutroo`.
pub fn home_dir() -> PathBuf {
    match std::env::var_os("CUTROO_HOME").filter(|v| !v.is_empty()) {
        Some(h) => PathBuf::from(h),
        None => user_home().join(".cutroo"),
    }
}

pub fn user_home() -> PathBuf {
    PathBuf::from(std::env::var_os("HOME").unwrap_or_default())
}

pub fn path(home: &Path) -> PathBuf {
    home.join("settings.json")
}

fn read(home: &Path) -> Result<Map<String, Value>, String> {
    let p = path(home);
    let text = match std::fs::read_to_string(&p) {
        Ok(t) => t,
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => return Ok(Map::new()),
        Err(e) => return Err(format!("cannot read {}: {e}", p.display())),
    };
    match serde_json::from_str(&text) {
        Ok(Value::Object(m)) => Ok(m),
        _ => Err(format!(
            "{} is not valid; fix or remove it first",
            p.display()
        )),
    }
}

/// The settings for use: a missing or unreadable file gives the defaults.
pub fn load(home: &Path) -> Settings {
    let m = read(home).unwrap_or_default();
    let text = |k: &str| m.get(k).and_then(Value::as_str).map(str::to_string);
    Settings {
        cli: text("cli")
            .filter(|c| CLIS.contains(&c.as_str()))
            .unwrap_or_else(|| "claude".to_string()),
        slack_webhook: text("slack_webhook").filter(|w| slack::valid_webhook(w)),
    }
}

/// Change what is given and keep the rest; an empty webhook turns Slack off. A file that
/// cannot be parsed is an error, never replaced.
pub fn update(home: &Path, cli: Option<&str>, slack_webhook: Option<&str>) -> Result<(), String> {
    let mut m = read(home)?;
    if let Some(c) = cli {
        if !CLIS.contains(&c) {
            return Err(format!("unknown AI tool: {c}"));
        }
        m.insert("cli".into(), c.into());
    }
    match slack_webhook.map(str::trim) {
        None => {}
        Some("") => {
            m.shift_remove("slack_webhook");
        }
        Some(w) if slack::valid_webhook(w) => {
            m.insert("slack_webhook".into(), w.into());
        }
        Some(_) => return Err("not a Slack webhook address".to_string()),
    }
    fsio::atomic_write_json(&Value::Object(m), &path(home)).map_err(|e| e.to_string())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_change_keeps_the_rest_and_an_empty_webhook_turns_slack_off() {
        let d = tempfile::tempdir().unwrap();
        assert_eq!(load(d.path()).cli, "claude");
        let hook = "https://hooks.slack.com/services/T0/B0/abc";
        update(d.path(), Some("codex"), Some(hook)).unwrap();
        update(d.path(), Some("cursor"), None).unwrap();
        let s = load(d.path());
        assert_eq!(
            (s.cli.as_str(), s.slack_webhook.as_deref()),
            ("cursor", Some(hook))
        );
        update(d.path(), None, Some("")).unwrap();
        assert_eq!(load(d.path()).slack_webhook, None);
        assert!(update(d.path(), Some("other"), None).is_err());
        assert!(update(d.path(), None, Some("https://example.com")).is_err());
    }

    #[test]
    fn a_corrupt_file_is_never_overwritten() {
        let d = tempfile::tempdir().unwrap();
        std::fs::write(path(d.path()), "{broken").unwrap();
        assert_eq!(load(d.path()).cli, "claude");
        assert!(update(d.path(), Some("codex"), None).is_err());
        assert_eq!(std::fs::read_to_string(path(d.path())).unwrap(), "{broken");
    }

    #[cfg(unix)]
    #[test]
    fn only_the_owner_can_read_the_file() {
        use std::os::unix::fs::PermissionsExt;
        let d = tempfile::tempdir().unwrap();
        update(d.path(), Some("codex"), None).unwrap();
        let mode = std::fs::metadata(path(d.path()))
            .unwrap()
            .permissions()
            .mode();
        assert_eq!(mode & 0o777, 0o600);
    }
}

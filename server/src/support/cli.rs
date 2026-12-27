//! The AI CLIs a job can run on.

use super::path::{find_on_path, with_installer_dirs};
use std::path::PathBuf;

/// The CLIs Settings offers. Cursor runs video jobs only.
pub const CLIS: [&str; 3] = ["claude", "codex", "cursor"];
/// The Claude model every job uses.
pub const GENERAL: &str = "sonnet";

/// Executable names a CLI may be installed under, in lookup order. The specific
/// `cursor-agent` goes first, so an unrelated `agent` on `PATH` is not run.
fn candidates(cli: &str) -> &'static [&'static str] {
    match cli {
        "claude" => &["claude"],
        "codex" => &["codex"],
        "cursor" => &["cursor-agent", "agent"],
        _ => &[],
    }
}

/// The program to start for `cli`: whichever name is on `PATH`, else the first.
pub fn resolved_program(cli: &str) -> String {
    let path = std::env::var("PATH").unwrap_or_default();
    let names = candidates(cli);
    names
        .iter()
        .find(|n| find_on_path(n, &path).is_some())
        .or(names.first())
        .map_or_else(|| cli.to_string(), |n| n.to_string())
}

/// The server's `PATH` and the folders installers use.
pub fn search_path() -> String {
    let home = std::env::var_os("HOME").map(PathBuf::from);
    with_installer_dirs(&std::env::var("PATH").unwrap_or_default(), home.as_deref())
}

/// Where `cli` is installed on this Mac.
pub fn installed_program(cli: &str) -> Option<PathBuf> {
    let path = search_path();
    candidates(cli).iter().find_map(|n| find_on_path(n, &path))
}

pub fn model_args(model: &str) -> [String; 2] {
    ["--model".to_string(), model.to_string()]
}

pub fn budget_args(usd: f64) -> [String; 2] {
    ["--max-budget-usd".to_string(), format!("{usd:.2}")]
}

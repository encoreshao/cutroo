//! The AI CLIs a job can run on.

use super::path::find_on_path;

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

pub fn model_args(model: &str) -> [String; 2] {
    ["--model".to_string(), model.to_string()]
}

pub fn budget_args(usd: f64) -> [String; 2] {
    ["--max-budget-usd".to_string(), format!("{usd:.2}")]
}

//! Where the Creator's skills are installed.
//!
//! Both skills install in more than one way, so nothing else in the Creator names a
//! fixed folder for their code:
//! - a Codex plugin: a versioned folder under `~/.codex/plugins/cache/`;
//! - a Claude Code plugin: a versioned folder under `<config>/plugins/cache/`, named by
//!   that profile's `plugins/installed_plugins.json` and replaced on every update;
//! - by hand: a clone, with links (or the clone itself) under `<config>/skills/`.
//!
//! `<config>` is `~/.claude`, and the profile named by `CLAUDE_CONFIG_DIR` when that
//! folder is inside the user's home. A job only reads the skill's files, so a copy in
//! either profile serves.

use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};

/// The inspire-video repository as installed: `inspire-video` and `inspire-showcase`
/// share its `scripts/`, `video/` and `templates/`.
#[derive(Debug, Clone, PartialEq)]
pub struct Engine {
    /// The folder holding `scripts/` and `skills/`: a job's working directory.
    pub root: PathBuf,
    /// Where `output/` and `voices/` are kept: `root` itself for a clone, the data
    /// folder a plugin copy's `scripts/prepare.sh` links them to otherwise.
    pub data: PathBuf,
    /// A plugin copy: `scripts/prepare.sh` must run before a job to link the data folder
    /// and install what a fresh copy is missing.
    pub plugin: bool,
}

impl Engine {
    /// A skill's file, relative to [`Engine::root`].
    pub fn skill_file(name: &str) -> String {
        format!("skills/{name}/SKILL.md")
    }

    /// Whether this install carries the skill `name`.
    pub fn has_skill(&self, name: &str) -> bool {
        self.root.join(Self::skill_file(name)).is_file()
    }
}

/// Where inspire-video keeps its videos, projects and voices whichever way it is
/// installed (the skill's own default data folder), and where a script install's clone
/// lives.
pub fn data_dir(user_home: &Path) -> PathBuf {
    user_home.join(".inspire-video")
}

/// The Claude Code profiles to look in, the job's own first.
pub(crate) fn config_dirs(user_home: &Path) -> Vec<PathBuf> {
    config_dirs_from(user_home, std::env::var_os("CLAUDE_CONFIG_DIR").as_deref())
}

fn config_dirs_from(user_home: &Path, env: Option<&std::ffi::OsStr>) -> Vec<PathBuf> {
    let default = user_home.join(".claude");
    let mut dirs = Vec::new();
    // Only a profile inside this home: a sandboxed or test home never reads the real one.
    if let Some(dir) = env.map(PathBuf::from) {
        if dir.starts_with(user_home) && dir != default && dir != user_home {
            dirs.push(dir);
        }
    }
    dirs.push(default);
    dirs
}

/// The folder a profile installed the plugin `plugin` into (from any marketplace), as
/// its `plugins/installed_plugins.json` records it.
fn plugin_root(config_dir: &Path, plugin: &str) -> Option<PathBuf> {
    let text = std::fs::read_to_string(config_dir.join("plugins/installed_plugins.json")).ok()?;
    let record: serde_json::Value = serde_json::from_str(&text).ok()?;
    let prefix = format!("{plugin}@");
    record
        .get("plugins")?
        .as_object()?
        .iter()
        .filter(|(key, _)| key.starts_with(&prefix))
        .filter_map(|(_, installs)| installs.as_array())
        .flatten()
        .filter_map(|install| install.get("installPath")?.as_str())
        .map(PathBuf::from)
        .find(|path| path.is_dir())
}

/// The newest copy of the plugin `plugin` that Codex installed; it deletes the copy when
/// the plugin is removed.
fn codex_plugin_root(user_home: &Path, plugin: &str) -> Option<PathBuf> {
    let own = crate::support::codex::codex_home();
    let homes = [
        Some(own).filter(|h| h.starts_with(user_home)),
        Some(user_home.join(".codex")),
    ];
    homes.into_iter().flatten().find_map(|home| {
        std::fs::read_dir(home.join("plugins/cache").join(plugin).join(plugin))
            .ok()?
            .flatten()
            .map(|e| e.path())
            .filter(|p| p.join("skills").is_dir())
            .max_by_key(|p| p.metadata().and_then(|m| m.modified()).ok())
    })
}

/// Every plugin copy of `plugin`, Claude Code's first.
fn plugin_roots(user_home: &Path, plugin: &str) -> Vec<PathBuf> {
    config_dirs(user_home)
        .iter()
        .filter_map(|config| plugin_root(config, plugin))
        .chain(codex_plugin_root(user_home, plugin))
        .collect()
}

/// The installed inspire-video repository: the clone in the data folder when it holds
/// the skills (a script install, or a working copy), a plugin copy otherwise.
pub fn engine(user_home: &Path) -> Option<Engine> {
    let data = data_dir(user_home);
    let clone = Engine {
        root: data.clone(),
        data: data.clone(),
        plugin: false,
    };
    if clone.has_skill("inspire-video") {
        return Some(clone);
    }
    plugin_roots(user_home, "inspire-video")
        .into_iter()
        .map(|root| Engine {
            root,
            data: data.clone(),
            plugin: true,
        })
        .find(|e| e.has_skill("inspire-video"))
}

/// The folder holding video-scout's `SKILL.md` and `references/`.
pub fn scout_skill(user_home: &Path) -> Option<PathBuf> {
    let nested = "skills/video-scout";
    config_dirs(user_home)
        .iter()
        .flat_map(|config| {
            let by_hand = config.join(nested);
            [
                // A link to the skill folder, or a copy of it.
                by_hand.clone(),
                // A clone of the whole repository, which keeps the skill in `skills/`.
                by_hand.join(nested),
            ]
        })
        .chain(
            plugin_roots(user_home, "video-scout")
                .into_iter()
                .map(|root| root.join(nested)),
        )
        .find(|dir| dir.join("SKILL.md").is_file())
}

/// The CLIs that can install the skills, both with the same plugin repositories.
pub const INSTALLERS: [&str; 2] = ["claude", "codex"];

/// The repositories with a skill that is not installed.
pub fn missing_repos(user_home: &Path) -> Vec<&'static str> {
    let engine = engine(user_home);
    let has = |name: &str| engine.as_ref().is_some_and(|e| e.has_skill(name));
    let mut missing = Vec::new();
    if scout_skill(user_home).is_none() {
        missing.push("video-scout");
    }
    if !has("inspire-video") || !has("inspire-showcase") {
        missing.push("inspire-video");
    }
    missing
}

/// The plugin copy whose Python and Node packages are still to be installed. Its own
/// script installs the Node ones last.
pub fn unprepared(user_home: &Path) -> Option<Engine> {
    engine(user_home).filter(|e| e.plugin && !e.root.join("video/node_modules/remotion").is_dir())
}

/// Install the missing skills as plugins of `cli`, with its own command line, and then the
/// packages they need, which a first job would otherwise wait for.
pub fn install(user_home: &Path, cli: &str) -> Result<(), String> {
    if !missing_repos(user_home).is_empty() {
        let program = crate::support::cli::installed_program(cli)
            .ok_or_else(|| format!("{cli} is not installed"))?;
        let path = crate::support::cli::search_path();
        install_with(user_home, cli, &|args| {
            run(Command::new(&program).args(args).env("PATH", &path))
        })?;
    }
    let Some(engine) = unprepared(user_home) else {
        return Ok(());
    };
    // The same `PATH` as a job, so the packages land in the Python a job will use.
    let path = super::spawn::launch_path(&super::spawn::user_path(), Some(user_home));
    run(Command::new("/bin/bash")
        .arg("scripts/prepare.sh")
        .current_dir(&engine.root)
        .env("INSPIRE_VIDEO_HOME", &engine.data)
        .env("PATH", path))
    .map_err(|e| format!("the skills are there, but not the packages they need: {e}"))
}

fn install_with(
    user_home: &Path,
    cli: &str,
    run: &dyn Fn(&[&str]) -> Result<(), String>,
) -> Result<(), String> {
    let verb = if cli == "codex" { "add" } else { "install" };
    for repo in missing_repos(user_home) {
        run(&[
            "plugin",
            "marketplace",
            "add",
            &format!("encoreshao/{repo}"),
        ])?;
        run(&["plugin", verb, &format!("{repo}@{repo}")])?;
    }
    match missing_repos(user_home)[..] {
        [] => Ok(()),
        [repo, ..] => Err(format!(
            "{repo} was installed, but an older copy without the skill is still in use"
        )),
    }
}

fn run(command: &mut Command) -> Result<(), String> {
    let out = command
        // Git gives up instead of asking for a password or waiting on a dead connection.
        .env("GIT_TERMINAL_PROMPT", "0")
        .env("GIT_HTTP_LOW_SPEED_LIMIT", "1000")
        .env("GIT_HTTP_LOW_SPEED_TIME", "60")
        .stdin(Stdio::null())
        .output()
        .map_err(|e| e.to_string())?;
    if out.status.success() {
        return Ok(());
    }
    let text = [out.stdout, out.stderr].map(|b| String::from_utf8_lossy(&b).trim().to_string());
    let last = text.iter().rev().find_map(|t| t.lines().last());
    Err(last.map_or_else(|| out.status.to_string(), |l| l.chars().take(300).collect()))
}

#[cfg(test)]
pub(crate) mod testing {
    use super::*;

    pub fn write(path: &Path, text: &str) {
        std::fs::create_dir_all(path.parent().unwrap()).unwrap();
        std::fs::write(path, text).unwrap();
    }

    /// A script install: the clone in `~/.inspire-video`, with both skills or one.
    pub fn install_clone(home: &Path, showcase: bool) {
        let root = data_dir(home);
        write(&root.join(Engine::skill_file("inspire-video")), "x");
        if showcase {
            write(&root.join(Engine::skill_file("inspire-showcase")), "x");
        }
    }

    /// A plugin install of `plugin` in the profile `config`, holding `skills`; returns
    /// its versioned folder.
    pub fn install_plugin(config: &Path, plugin: &str, skills: &[&str]) -> PathBuf {
        let root = config.join(format!("plugins/cache/{plugin}/{plugin}/abc123"));
        for skill in skills {
            write(&root.join(Engine::skill_file(skill)), "x");
        }
        let record = serde_json::json!({"version": 2, "plugins": {
            format!("{plugin}@{plugin}"): [{"scope": "user", "installPath": root}],
            "other@elsewhere": [{"scope": "user", "installPath": config.join("nowhere")}],
        }});
        write(
            &config.join("plugins/installed_plugins.json"),
            &record.to_string(),
        );
        root
    }
}

#[cfg(test)]
mod tests {
    use super::testing::*;
    use super::*;

    #[test]
    fn nothing_installed_finds_nothing() {
        let home = tempfile::tempdir().unwrap();
        assert_eq!(engine(home.path()), None);
        assert_eq!(scout_skill(home.path()), None);
        // The data folder alone (videos made earlier) is not an install.
        std::fs::create_dir_all(data_dir(home.path()).join("output/final")).unwrap();
        assert_eq!(engine(home.path()), None);
    }

    #[test]
    fn a_clone_in_the_data_folder_is_its_own_engine_and_data() {
        let home = tempfile::tempdir().unwrap();
        install_clone(home.path(), false);
        let e = engine(home.path()).unwrap();
        assert_eq!(e.root, home.path().join(".inspire-video"));
        assert_eq!((e.data.clone(), e.plugin), (e.root.clone(), false));
        assert!(e.has_skill("inspire-video") && !e.has_skill("inspire-showcase"));
    }

    #[test]
    fn a_plugin_install_runs_from_its_cache_folder_and_keeps_data_in_the_data_folder() {
        let home = tempfile::tempdir().unwrap();
        let root = install_plugin(
            &home.path().join(".claude"),
            "inspire-video",
            &["inspire-video", "inspire-showcase"],
        );
        let e = engine(home.path()).unwrap();
        assert_eq!(e.root, root);
        assert_eq!(e.data, home.path().join(".inspire-video"));
        assert!(e.plugin && e.has_skill("inspire-showcase"));
    }

    #[test]
    fn a_clone_wins_over_a_plugin_copy() {
        let home = tempfile::tempdir().unwrap();
        install_plugin(
            &home.path().join(".claude"),
            "inspire-video",
            &["inspire-video"],
        );
        install_clone(home.path(), true);
        assert!(!engine(home.path()).unwrap().plugin);
    }

    #[test]
    fn a_plugin_recorded_but_gone_from_disk_is_not_installed() {
        let home = tempfile::tempdir().unwrap();
        let root = install_plugin(
            &home.path().join(".claude"),
            "inspire-video",
            &["inspire-video"],
        );
        std::fs::remove_dir_all(root).unwrap();
        assert_eq!(engine(home.path()), None);
        write(
            &home.path().join(".claude/plugins/installed_plugins.json"),
            "not json",
        );
        assert_eq!(engine(home.path()), None);
    }

    #[test]
    fn video_scout_is_found_as_a_skill_folder_a_repository_clone_or_a_plugin() {
        let home = tempfile::tempdir().unwrap();
        let config = home.path().join(".claude");
        let plugin = install_plugin(&config, "video-scout", &["video-scout"]);
        assert_eq!(
            scout_skill(home.path()),
            Some(plugin.join("skills/video-scout"))
        );
        // A clone of the repository under ~/.claude/skills keeps the skill one level down.
        let clone = config.join("skills/video-scout");
        write(&clone.join("skills/video-scout/SKILL.md"), "x");
        assert_eq!(
            scout_skill(home.path()),
            Some(clone.join("skills/video-scout"))
        );
        // The skill folder itself (a link or a copy) comes first.
        write(&clone.join("SKILL.md"), "x");
        assert_eq!(scout_skill(home.path()), Some(clone));
    }

    fn install_codex_plugin(home: &Path, plugin: &str, skills: &[&str]) -> PathBuf {
        let root = home.join(format!(".codex/plugins/cache/{plugin}/{plugin}/1.0.0"));
        for skill in skills {
            write(&root.join(Engine::skill_file(skill)), "x");
        }
        root
    }

    #[test]
    fn plugins_installed_in_codex_are_found_after_claudes() {
        let home = tempfile::tempdir().unwrap();
        let scout = install_codex_plugin(home.path(), "video-scout", &["video-scout"]);
        let root = install_codex_plugin(home.path(), "inspire-video", &["inspire-video"]);
        assert_eq!(
            scout_skill(home.path()),
            Some(scout.join("skills/video-scout"))
        );
        let e = engine(home.path()).unwrap();
        assert_eq!((e.root, e.plugin), (root, true));
        let claude = install_plugin(
            &home.path().join(".claude"),
            "inspire-video",
            &["inspire-video"],
        );
        assert_eq!(engine(home.path()).unwrap().root, claude);
    }

    #[test]
    fn installing_also_runs_the_setup_of_a_plugin_copy_once() {
        let home = tempfile::tempdir().unwrap();
        install_codex_plugin(home.path(), "video-scout", &["video-scout"]);
        let root = install_codex_plugin(
            home.path(),
            "inspire-video",
            &["inspire-video", "inspire-showcase"],
        );
        let script = root.join("scripts/prepare.sh");
        write(&script, "echo 'no network' >&2; exit 1");
        assert!(install(home.path(), "")
            .unwrap_err()
            .ends_with("no network"));
        write(
            &script,
            "mkdir -p video/node_modules/remotion && echo \"$INSPIRE_VIDEO_HOME\" > data",
        );
        assert_eq!(install(home.path(), ""), Ok(()));
        assert_eq!(unprepared(home.path()), None);
        let data = std::fs::read_to_string(root.join("data")).unwrap();
        assert_eq!(data.trim(), data_dir(home.path()).to_str().unwrap());
        write(&script, "exit 1");
        assert_eq!(install(home.path(), ""), Ok(()), "not run again");
    }

    #[test]
    fn install_adds_only_what_is_missing_and_checks_that_it_arrived() {
        let home = tempfile::tempdir().unwrap();
        install_codex_plugin(home.path(), "video-scout", &["video-scout"]);
        let calls = std::cell::RefCell::new(Vec::new());
        let nothing_arrives = |args: &[&str]| {
            calls.borrow_mut().push(args.join(" "));
            Ok(())
        };
        assert!(install_with(home.path(), "claude", &nothing_arrives).is_err());
        assert_eq!(
            calls.take(),
            [
                "plugin marketplace add encoreshao/inspire-video",
                "plugin install inspire-video@inspire-video"
            ]
        );
        let refused = |_: &[&str]| Err("offline".to_string());
        assert_eq!(
            install_with(home.path(), "codex", &refused),
            Err("offline".to_string())
        );
        let arrives = |args: &[&str]| {
            if args[1] == "add" {
                install_codex_plugin(
                    home.path(),
                    "inspire-video",
                    &["inspire-video", "inspire-showcase"],
                );
            }
            Ok(())
        };
        assert_eq!(install_with(home.path(), "codex", &arrives), Ok(()));
        // All there: nothing runs.
        assert_eq!(install_with(home.path(), "claude", &refused), Ok(()));
    }

    #[test]
    fn the_jobs_own_profile_is_searched_first_but_only_inside_this_home() {
        let home = Path::new("/Users/u");
        let dirs = |env: &str| config_dirs_from(home, Some(std::ffi::OsStr::new(env)));
        assert_eq!(
            dirs("/Users/u/.claude-work"),
            [home.join(".claude-work"), home.join(".claude")]
        );
        assert_eq!(dirs("/Users/u/.claude"), [home.join(".claude")]);
        assert_eq!(dirs("/Users/other/.claude"), [home.join(".claude")]);
        assert_eq!(config_dirs_from(home, None), [home.join(".claude")]);
    }
}

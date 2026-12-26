//! `PATH` lookups. A server started outside a terminal has a bare `PATH`, without the
//! folders where the AI CLIs, yt-dlp and node usually live.

use std::io::Read;
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};
use std::time::{Duration, Instant};

const PATH_MARKER: &str = "CUTROO_PATH=";
const SHELL_TIMEOUT: Duration = Duration::from_secs(10);

/// Where installers put CLIs that a `PATH` may not list; relative ones are under home.
const INSTALLER_BIN_DIRS: [&str; 6] = [
    ".local/bin",
    ".claude/local",
    ".npm-global/bin",
    ".bun/bin",
    "/opt/homebrew/bin",
    "/usr/local/bin",
];

pub fn find_on_path(name: &str, path: &str) -> Option<PathBuf> {
    path.split(':')
        .filter(|d| !d.is_empty())
        .map(|d| Path::new(d).join(name))
        .find(|p| is_executable(p))
}

#[cfg(unix)]
fn is_executable(p: &Path) -> bool {
    use std::os::unix::fs::PermissionsExt;
    std::fs::metadata(p)
        .map(|m| m.is_file() && m.permissions().mode() & 0o111 != 0)
        .unwrap_or(false)
}

#[cfg(not(unix))]
fn is_executable(p: &Path) -> bool {
    p.is_file()
}

fn installer_bin_dirs(home: Option<&Path>) -> Vec<PathBuf> {
    INSTALLER_BIN_DIRS
        .iter()
        .filter_map(|d| match (d.starts_with('/'), home) {
            (true, _) => Some(PathBuf::from(d)),
            (false, Some(h)) => Some(h.join(d)),
            (false, None) => None,
        })
        .collect()
}

/// `path` plus every installer folder that exists and is not listed yet.
pub fn with_installer_dirs(path: &str, home: Option<&Path>) -> String {
    let mut parts: Vec<String> = path
        .split(':')
        .filter(|d| !d.is_empty())
        .map(str::to_string)
        .collect();
    for d in installer_bin_dirs(home) {
        let d = d.display().to_string();
        if Path::new(&d).is_dir() && !parts.contains(&d) {
            parts.push(d);
        }
    }
    parts.join(":")
}

/// The absolute path of a bare `name` that `path` lacks but an installer folder has.
pub fn locate_off_path(name: &str, path: &str, home: Option<&Path>) -> Option<PathBuf> {
    if name.contains('/') || find_on_path(name, path).is_some() {
        return None;
    }
    installer_bin_dirs(home)
        .iter()
        .find_map(|d| find_on_path(name, &d.display().to_string()))
}

pub fn expand_home(path: &str, home: &Path) -> String {
    if path == "~" {
        return home.display().to_string();
    }
    match path.strip_prefix("~/") {
        Some(rest) => home.join(rest).display().to_string(),
        None => path.to_string(),
    }
}

/// `first`'s folders, then those of `second` it lacks.
fn merge_paths(first: &str, second: &str) -> String {
    let mut dirs: Vec<&str> = Vec::new();
    for d in first.split(':').chain(second.split(':')) {
        if !d.is_empty() && !dirs.contains(&d) {
            dirs.push(d);
        }
    }
    dirs.join(":")
}

/// `current` with the login shell's `PATH` in front; `current` alone when the shell
/// cannot be asked or takes too long.
pub fn login_shell_path(shell: &str, current: &str) -> String {
    match ask_shell(shell) {
        Some(login) => merge_paths(&login, current),
        None => current.to_string(),
    }
}

fn ask_shell(shell: &str) -> Option<String> {
    let mut command = Command::new(shell);
    command
        .args(["-i", "-l", "-c"])
        .arg(format!("printf '\\n{PATH_MARKER}%s\\n' \"$PATH\""))
        .stdin(Stdio::null())
        .stdout(Stdio::piped())
        .stderr(Stdio::null());
    // Its own session: an interactive shell must not take over our terminal.
    #[cfg(unix)]
    unsafe {
        use std::os::unix::process::CommandExt;
        command.pre_exec(|| {
            libc::setsid();
            Ok(())
        });
    }
    let mut child = command.spawn().ok()?;
    let mut out = child.stdout.take()?;
    let (tx, rx) = std::sync::mpsc::channel();
    std::thread::spawn(move || {
        let mut text = Vec::new();
        let _ = out.read_to_end(&mut text);
        let _ = tx.send(String::from_utf8_lossy(&text).into_owned());
    });
    let deadline = Instant::now() + SHELL_TIMEOUT;
    let text = rx.recv_timeout(SHELL_TIMEOUT).ok();
    while text.is_some() && Instant::now() < deadline {
        if child.try_wait().ok()?.is_some() {
            break;
        }
        std::thread::sleep(Duration::from_millis(10));
    }
    let _ = child.kill();
    let _ = child.wait();
    text?
        .lines()
        .find_map(|l| l.strip_prefix(PATH_MARKER))
        .map(str::trim)
        .filter(|p| !p.is_empty())
        .map(String::from)
}

#[cfg(all(test, unix))]
mod tests {
    use super::*;
    use std::os::unix::fs::PermissionsExt;

    fn script(path: &Path, body: &str) {
        std::fs::create_dir_all(path.parent().unwrap()).unwrap();
        std::fs::write(path, format!("#!/bin/sh\n{body}\n")).unwrap();
        std::fs::set_permissions(path, std::fs::Permissions::from_mode(0o755)).unwrap();
    }

    #[test]
    fn the_login_shells_path_goes_first_and_a_broken_shell_changes_nothing() {
        let d = tempfile::tempdir().unwrap();
        let shell = d.path().join("sh");
        script(&shell, "echo noise; echo 'CUTROO_PATH=/login:/usr/bin'");
        let got = login_shell_path(&shell.display().to_string(), "/usr/bin:/ours");
        assert_eq!(got, "/login:/usr/bin:/ours");
        assert_eq!(login_shell_path("/nonexistent/sh", "/ours"), "/ours");
    }

    #[test]
    fn a_cli_off_the_path_is_found_where_its_installer_puts_it() {
        let d = tempfile::tempdir().unwrap();
        let cli = d.path().join(".local/bin/cutroo-test-cli");
        script(&cli, "");
        let found = locate_off_path("cutroo-test-cli", "/usr/bin", Some(d.path()));
        assert_eq!(found, Some(cli));
        assert_eq!(locate_off_path("sh", "/bin", Some(d.path())), None);
        assert_eq!(
            expand_home("~/x", d.path()),
            d.path().join("x").display().to_string()
        );
    }
}

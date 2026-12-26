//! Whether a job's process is alive, and stopping its whole group.

use std::time::{Duration, Instant};

/// Whether `pid` still runs; a finished child of this process is reaped on the way.
#[cfg(unix)]
pub fn process_alive(pid: i64) -> bool {
    let Ok(pid) = i32::try_from(pid) else {
        return false;
    };
    if pid <= 0 {
        return false;
    }
    let mut wstatus = 0;
    let r = unsafe { libc::waitpid(pid, &mut wstatus, libc::WNOHANG) };
    if r == 0 {
        return true;
    }
    if r == pid {
        return false;
    }
    // ECHILD: not our child.
    match unsafe { libc::kill(pid, 0) } {
        0 => true,
        _ => std::io::Error::last_os_error().raw_os_error() == Some(libc::EPERM),
    }
}

#[cfg(not(unix))]
pub fn process_alive(_pid: i64) -> bool {
    false
}

/// `_kill_process_group`: SIGTERM the whole group (every run is launched in its
/// own session, so its pid is its pgid), escalating to SIGKILL if it is still
/// alive after `wait`.
#[cfg(unix)]
pub fn kill_process_group(pid: i64, wait: Duration, poll: Duration) {
    let Ok(pid) = i32::try_from(pid) else { return };
    if pid <= 1 {
        return;
    }
    if unsafe { libc::killpg(pid, libc::SIGTERM) } != 0
        && std::io::Error::last_os_error().raw_os_error() == Some(libc::ESRCH)
    {
        return;
    }
    let deadline = Instant::now() + wait;
    while Instant::now() < deadline {
        if !process_alive(i64::from(pid)) {
            return;
        }
        std::thread::sleep(poll);
    }
    unsafe {
        libc::killpg(pid, libc::SIGKILL);
    }
}

#[cfg(not(unix))]
pub fn kill_process_group(_pid: i64, _wait: Duration, _poll: Duration) {}

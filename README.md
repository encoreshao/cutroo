# Cutroo

Find good talks, turn them into short bilingual videos, and prepare the publish text.
Runs on your Mac only.

The backend works; the React frontend is being built.

    make server    # the API at http://127.0.0.1:7788
    make check     # format, lints and tests
    make import    # copy your Creator history from LoopX, once

Needs Rust (rustup installs the pinned version by itself), one AI CLI (Claude Code, Codex or
Cursor), and two skills installed in Claude Code: `video-scout` and `inspire-video`.

- `server/src/creator`: jobs, agent launching, skills, videos and publish text
- `server/src/api`: the HTTP API
- `server/src/support`: files, processes, the Codex sandbox, Slack
- Data: `~/.cutroo` (`CUTROO_HOME` overrides it). Videos stay in `~/.inspire-video`, search
  results in `~/.video-scout`.
- Design and plans: `docs/superpowers/`

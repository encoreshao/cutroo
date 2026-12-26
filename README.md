# Cutroo

Find good talks, turn them into short bilingual videos, and prepare the publish text.
Runs on your Mac only.

    make start     # build and run: http://127.0.0.1:7788
    make dev       # the same with live reload: http://localhost:5173
    make import    # copy your Creator history from LoopX, once
    make check     # format, lints, types, tests and build

Port 7788 taken? Add `PORT=8000`. The first run installs what the page needs. You need Node 22 or newer, Rust through rustup (it
installs the pinned version by itself), one AI CLI (Claude Code, Codex or Cursor), and two
skills installed in Claude Code: `video-scout` and `inspire-video`. Settings shows whether the
skills are there and how to add them.

- `web`: the page (React, TypeScript, Vite); `src/locales` holds the translations
- `server/src/creator`: jobs, agent launching, skills, videos and publish text
- `server/src/api`: the HTTP API
- `server/src/support`: files, processes, the Codex sandbox, Slack
- Data: `~/.cutroo` (`CUTROO_HOME` overrides it). Videos stay in `~/.inspire-video`, search
  results in `~/.video-scout`.
- Design and plans: `docs/superpowers/`

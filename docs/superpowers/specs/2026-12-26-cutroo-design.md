# Cutroo: design

Status: approved, backend built. Date: 2026-12-26.

## Intent

Move the Creator feature out of LoopX into its own app, Cutroo: find good talks, turn them
into short bilingual videos, and prepare the publish text. It must be easy to start and run
locally. The reason for the split was not stated; this design assumes a faithful port for
the owner's own use, not a redesign for other people.

## Goals

- Every Creator feature works in Cutroo, on its own, with LoopX not installed.
- Rust backend, React frontend, one command to run.
- Existing job history, approvals and published marks carry over.
- LoopX no longer contains Creator, and everything else in it still works.

## Not included

Accounts, hosting, a Mac app, chat, direct publishing to platforms, new video features.

## Must not happen

- Losing or changing the data in `~/.loopx`, `~/.inspire-video` or `~/.video-scout` during the move.
- Loosening the limits on what a video or search agent may read, write or run.
- Removing Creator from LoopX before Cutroo is shown to work.

## Approaches

1. **Separate repo with its own copy of the agent launcher (chosen).** Independent and simple
   to run. Cost: launcher fixes have to be made in both repos.
2. Another crate and app inside LoopX's repo. Less duplication, but not really moved out.
3. A shared library used by both. No duplication, but both repos are tied to its releases.

## Structure

    cutroo/
      server/    Rust (axum): moved Creator modules, JSON API, serves the built UI
      web/       React + TypeScript + Vite
      Makefile   setup, dev, start, test, import

- `make setup` checks the tools and installs web packages.
- `make dev` runs the server and Vite with live reload; Vite forwards `/api` to the server.
- `make start` builds both and serves everything at http://127.0.0.1:7788.
- `make import` copies LoopX's Creator data.

## Backend

- These modules move with their tests: jobs, layouts, logfmt, notify, progress, scout, skills,
  spawn, state, templates, uploads, videos, voices. The few LoopX helpers they use (atomic
  writes, process checks, PATH lookup, Codex sandbox command) are copied in, trimmed to need.
- The page's 18 routes become `/api` routes: JSON for data and actions, byte ranges for media,
  sanitized log output.
- The server listens on 127.0.0.1 only and checks the `Host` header. Every write also needs a
  same-origin check and a per-run token.
- Agent rules keep today's limits and spend caps (8 USD per video, 2 USD per search). They
  also deny reading `~/.cutroo`, and still deny `~/.loopx`.
- AI tool: Claude (default), Codex or Cursor, chosen in Cutroo's settings. Cursor runs video
  jobs only and without the fixed limits, as today; the settings screen says so.
- LoopX's Claude account picker does not come along: jobs use the account of the environment
  Cutroo was started from.

## Frontend

- Same five tabs: Discover, Library, Showcase, Videos, Jobs. Same filters, dialogs, log panel,
  live progress, rights confirmation and two-step deletes.
- The look is an iOS-style app of its own, light and dark: a sidebar with colored icons that
  becomes a bottom tab bar on a phone, the running job shown there on every tab, and an open video
  lit by the colors of its cover. It follows the system, or the Appearance choice in Settings.
- English, Chinese, Japanese and French, reusing the existing translations.
- Settings: video layout, AI tool, Slack, language, and whether the needed skills are installed.
- Job updates poll every 2 seconds while the page is visible, without reloading the page.
- Sharing uses the browser's share feature; Open folder still opens Finder.

## Data

- Cutroo's own files go in `~/.cutroo` (`CUTROO_HOME` overrides it, and tests always do).
- Videos and search results stay in `~/.inspire-video` and `~/.video-scout`.
- Import copies `~/.loopx/creator/` and `~/.loopx/creator.json`. It never writes to
  `~/.loopx`, skips running jobs, and refuses to replace existing Cutroo data. Logs that end
  with LoopX's `loopx-exit=` line are still understood.

## Slack

One message per finished job, as today, through a Slack incoming webhook address entered in
Cutroo's settings and stored in a file only the owner can read. Off until it is set.
LoopX's Slack credentials are not copied.

## LoopX changes, after Cutroo works

- Move the shared launcher and sandbox code from `creator/spawn.rs` to a neutral module. Fix now,
  Release MR, orchestrations and the issue loop use it and must behave the same.
- Remove the Creator page, assets, chat tools and their eval cases, the Slack notifier,
  Tasks/Office/search/Skills entries, translations, and the Mac menu, island names and share
  handler where only Creator uses them.
- Regenerate page snapshots and add a changelog line under Removed.
- Run the paid chat eval before and after, as LoopX's rules require (3 USD default each).
- Leave `~/.loopx/creator*` on disk.

## Checks

- Cutroo: moved Rust tests, API tests against temp folders, frontend tests, and browser
  screenshots of every tab in light and dark, empty and filled.
- One real search job run from Cutroo (capped at 2 USD). A real video job only if asked.
- Import tested on a copy first, then run on the real data.
- LoopX: its full `ci-check.sh` and the Swift tests.

## Order

1. Backend. 2. Frontend. 3. Import and a real check. 4. Removal from LoopX.

LoopX changes are left uncommitted for review. Nothing is pushed, and no GitHub repo is
created, unless asked.

## Left to the builder

Library choices, component structure, API shapes, and how the copied helpers are organised.

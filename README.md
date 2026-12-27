<img src="web/public/favicon.svg" alt="Cutroo logo" width="96" height="96">

# Cutroo

Find good talks, turn them into short bilingual videos, and prepare the publish text.
Cutroo runs on your Mac only, as a page in your browser.

- **Discover**: search for talks worth sharing, or paste a link (YouTube, TED, X, Vimeo and more).
- **Library**: every talk your searches have found.
- **Showcase**: make a promo video from a website, a repository or screenshots.
- **Videos**: review, approve and share finished videos, and copy their publish text.
- **Jobs**: progress, logs, time and cost of every run.

In English, Chinese, Japanese and French, in light and dark. Only use videos that you own or have
permission to reuse; Cutroo asks you to confirm this before each job.

## Start

    git clone https://github.com/encoreshao/cutroo.git
    cd cutroo
    ./start.sh         # start the backend and the page, and open http://127.0.0.1:7788
    ./start.sh --dev   # the same with live reload: http://localhost:5173

Ctrl-C stops both. Port 7788 taken? Run `PORT=8000 ./start.sh`. The first run also installs the
page's packages and builds the server, so it takes longer.

## What you need

- Node 22 or newer
- Rust through [rustup](https://rustup.rs), which installs the pinned version by itself
- One AI CLI, signed in: Claude Code, Codex or Cursor. Jobs run on your account and can cost money.
- The skills `video-scout` (searches), `inspire-video` (videos) and `inspire-showcase`
  (showcases, part of the inspire-video repository), installed in Claude Code

Settings shows whether the skills are there and how to add them. It also has the AI tool, the video
layout, an optional Slack message when a job finishes, the language, and light or dark.

## Development

    make check     # format, lints, types, tests and build
    make test      # only the tests
    make import    # copy your Creator history from LoopX, once

- `web`: the page (React, TypeScript, Vite); `src/locales` holds the translations
- `server/src/creator`: jobs, agent launching, skills, videos and publish text
- `server/src/api`: the HTTP API
- `server/src/support`: files, processes, the Codex sandbox, Slack
- `docs/superpowers`: design and plans

## Your data

Cutroo keeps its own files in `~/.cutroo` (`CUTROO_HOME` overrides it). Videos stay in
`~/.inspire-video`, search results in `~/.video-scout`. The server only answers on this Mac.

## License

[MIT](LICENSE). The icons are from [Lucide](https://lucide.dev), under
[their own license](web/LICENSE-lucide.txt).

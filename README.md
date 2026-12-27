<div align="center">

<h1>
  <picture>
    <source media="(prefers-color-scheme: dark)" srcset=".github/images/wordmark-dark.svg">
    <img src=".github/images/wordmark-light.svg" alt="Cutroo" width="420">
  </picture>
</h1>

**Find good talks, turn them into short bilingual videos, and prepare the publish text.**

[![License: MIT](https://img.shields.io/badge/license-MIT-blue.svg)](LICENSE)
![Platform: macOS](https://img.shields.io/badge/platform-macOS-lightgrey.svg)
![Rust 1.90](https://img.shields.io/badge/rust-1.90-orange.svg)
![Node 22 or newer](https://img.shields.io/badge/node-22%2B-brightgreen.svg)

[Quick start](#quick-start) · [How it works](#how-it-works) · [Configuration](#configuration) · [Costs and safety](#costs-and-safety) · [Development](#development)

<picture>
  <source media="(prefers-color-scheme: dark)" srcset=".github/images/discover-dark.webp">
  <img src=".github/images/discover-light.webp" alt="The Discover tab: a tile to turn a link into a short, a tile to find a talk, and ranked search results" width="900">
</picture>

</div>

Cutroo runs on your Mac and opens in your browser. It hands the work to an AI command-line tool that
you already use (Claude Code, Codex or Cursor), shows the progress, and keeps the finished videos
ready for you to review.

## Features

- **Discover**: search for talks worth sharing, ranked with a reason for each, or paste a link from
  YouTube, TED, X, Vimeo and most other public video pages.
- **Library**: every talk your searches have found, with search and filters.
- **Showcase**: a short promo video from a website, a repository or your own screenshots.
- **Videos**: review, approve and share finished videos, and copy the title, caption and hashtags
  for WeChat, Douyin, LinkedIn and Facebook.
- **Jobs**: the progress, log, time and cost of every run.
- **Your way**: English, Chinese, Japanese or French, in light or dark.

<picture>
  <source media="(prefers-color-scheme: dark)" srcset=".github/images/videos-dark.webp">
  <img src=".github/images/videos-light.webp" alt="The Videos tab: a video ready for review above a grid of covers with their status" width="900">
</picture>

<sub>The screenshots show made-up talks.</sub>

## Quick start

### 1. Check what you need

- macOS
- [Node](https://nodejs.org) 22 or newer
- Rust through [rustup](https://rustup.rs), which installs the pinned version by itself
- The command-line tool of Claude Code, Codex or Cursor, signed in
- Claude Code or Codex to install the skills in step 3

### 2. Start Cutroo

```bash
git clone https://github.com/encoreshao/cutroo.git
cd cutroo
./start.sh
```

The page opens at <http://127.0.0.1:7788>. The first start takes longer, because it installs
packages and builds the server. Press Ctrl-C to stop.

### 3. Install the skills

The skills do the searching and the video making. On **Discover**, press **Install the skills**, then
**Install in Claude Code** or **Install in Codex**. Either one is enough: every AI tool can use them.
This also installs the Python and Node packages they need, so it can take a few minutes.

- [video-scout](https://github.com/encoreshao/video-scout) finds talks.
- [inspire-video](https://github.com/encoreshao/inspire-video) makes the videos, and includes
  `inspire-showcase` for the Showcase tab.

<details>
<summary>Install them from a terminal instead</summary>

```bash
# Claude Code
claude plugin marketplace add encoreshao/video-scout
claude plugin install video-scout@video-scout
claude plugin marketplace add encoreshao/inspire-video
claude plugin install inspire-video@inspire-video

# Codex
codex plugin marketplace add encoreshao/video-scout
codex plugin add video-scout@video-scout
codex plugin marketplace add encoreshao/inspire-video
codex plugin add inspire-video@inspire-video
```

The first video job then installs the packages.

</details>

### 4. Make your first video

1. In **Discover**, paste a video link, or enter a topic and pick a result.
2. Confirm that you own the video or have permission to reuse it, then press **Generate**.
3. When the job is done, open the video under **Videos**, approve it, and copy its publish text.

## How it works

1. The page sends what you ask for to a small Rust server on your Mac.
2. The server starts your AI tool with the matching skill: `video-scout` to search, `inspire-video`
   to make a video, or `inspire-showcase` to make a promo.
3. The skill writes its results into a folder on your Mac, and its log feeds the live progress.
4. The page shows the finished videos and their publish text. Cutroo never posts anything for you.

## Configuration

**In Settings:** the AI tool, the video layout, a Slack message when a job finishes, the language,
and light or dark.

**When you start Cutroo:**

| Command | What it does |
| --- | --- |
| `PORT=8000 ./start.sh` | Uses another port |
| `NO_OPEN=1 ./start.sh` | Does not open the browser |
| `CUTROO_HOME=/path ./start.sh` | Keeps Cutroo's own files in another folder |

**Where your files are:**

| Folder | Contents |
| --- | --- |
| `~/.cutroo` | Settings, job history and logs |
| `~/.inspire-video` | Videos and their projects |
| `~/.video-scout` | Search results |

## Costs and safety

- **Jobs run on your own AI account and can cost money.** With Claude Code, a video job stops at
  8 USD and a search at 2 USD. Codex and Cursor jobs have no spending limit in Cutroo.
- **Cursor has no guard rails.** Nothing limits what a Cursor job may read or run, and it makes videos
  only. Finding talks needs Claude Code or Codex.
- **The server only answers on your Mac**, at 127.0.0.1. Your AI tool and the sites it visits still
  receive what a job sends them.
- **Respect copyright.** Only use videos that you own or have permission to reuse.

## Troubleshooting

| Problem | What to do |
| --- | --- |
| "Port 7788 is in use" | Cutroo may already be running. Open <http://127.0.0.1:7788>, or pick another port. |
| A skill says *Not installed* | Press **Install** under it, as in [step 3](#3-install-the-skills). |
| A job failed | Open **Jobs** and press **View log**. **Retry** starts it again. |

## Development

```bash
./start.sh --dev   # live reload of the page, at http://localhost:5173
make check         # format, lints, types, tests and build
make test          # only the tests
```

```text
server/              Rust server
  src/api/           the HTTP API
  src/creator/       jobs, agent launching, skills, videos and publish text
  src/support/       files, processes, the Codex sandbox, Slack
  tests/             API tests
web/                 the page: React, TypeScript, Vite
  src/locales/       translations
start.sh             starts both
```

## Contributing

Found a bug or have an idea? [Open an issue](https://github.com/encoreshao/cutroo/issues). For a pull
request, run `make check` first, and add new page text to all three files in `web/src/locales`.

## License

[MIT](LICENSE) © Encore Shao. The icons are from [Lucide](https://lucide.dev), under
[their own license](web/LICENSE-lucide.txt).

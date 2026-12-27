import { act, fireEvent, render, screen, waitFor, within } from "@testing-library/react";
import userEvent from "@testing-library/user-event";
import { beforeEach, expect, it, vi } from "vitest";
import { App } from "./App";
import { savedTheme } from "./theme";

const RUNNING = {
  id: "20260101-000000-1", kind: "generate", key: "https://youtu.be/abc", state: "running",
  started_at: "2026-01-01T00:00:00Z", started_ms: Date.now(), title: "A talk", incomplete_reason: null,
  duration_secs: null, cost_usd: null, turns: null,
  progress: { stage: 2, total: 8, percent: 20, label: "Transcribe" }, line: "whisper talk.mp4",
};
const DONE = { ...RUNNING, id: "20260101-000000-2", state: "failed", progress: null, line: null, duration_secs: 65, cost_usd: 0.5, turns: 3 };
const SOURCE = {
  rank: 1, title: "Calm <b>leaders</b>", url: "https://youtu.be/abc", usable_url: "https://youtu.be/abc", platform: "YouTube",
  channel: "TED", published: "2024", duration_s: 245, score: 91.2, grade: "Excellent", rationale: "Worth it", handoff_ready: true,
  segments: [], generated_slug: null, running_job: null,
};
const VIDEO = {
  slug: "road-trip", title: "Road trip", source_url: "https://youtu.be/abc", created_at: "2026-01-01T00:00:00Z", video: "v.mp4",
  cover: null, approved: false, published: false, status: "ready",
  copies: [
    { platform: "wechat", title: "标题", caption: "说明", hashtags: "#a", published: false },
    { platform: "douyin", title: "D", caption: "", hashtags: "", published: false },
  ],
  running_job: null, last_job: null,
};

let answers: Record<string, unknown>;
let sent: { method: string; path: string; token: string | null; body: unknown }[];
let token: string;

beforeEach(() => {
  token = "one";
  sent = [];
  answers = {
    discover: { run: null, latest: null, library_count: 0, skills_missing: false, running: [], layout: "classic", errors: [], root: "~/.video-scout" },
    library: { entries: [{ ...SOURCE, run: { id: "r", generated_at: "2026-01-01T00:00:00Z", mode: "topic", query: "calm" } }], errors: [] },
    videos: { videos: [VIDEO], missing: [], running: [], errors: [], root: "~/x" },
    jobs: { jobs: [], total: 0, stats: [] },
    settings: {
      cli: "claude", clis: ["claude", "codex", "cursor"], slack: false, layout: "classic", layouts: ["classic", "cinema"],
      layouts_supported: true, installers: ["claude", "codex"], packages_ready: false, skills: [{ name: "video-scout", repo: "video-scout", installed: false }],
    },
  };
  vi.stubGlobal("fetch", async (url: string, init: RequestInit = {}) => {
    const path = url.replace("/api/", "");
    const json = (body: unknown, status = 200) => new Response(JSON.stringify(body), { status });
    if (path === "session") return json({ token, version: "0" });
    if (init.method) {
      const got = new Headers(init.headers).get("x-cutroo-token");
      if (got !== token) return json({ error: { message: "This request came from another site", params: {} } }, 403);
      sent.push({ method: init.method, path, token: got, body: JSON.parse(init.body as string) });
      return json({ ok: true, message: "Settings saved", params: {} });
    }
    if (!(path in answers)) throw new TypeError("offline");
    return json(answers[path]);
  });
  history.replaceState(null, "", "/");
});

const open = (path: string) => {
  history.replaceState(null, "", path);
  return render(<App />);
};
const button = (name: string | RegExp) => screen.findByRole("button", { name });

it("generates from a link only once the rights are confirmed", async () => {
  open("/discover");
  const section = (await screen.findByRole("heading", { name: "Turn a link into a short" })).closest("section")!;
  const go = within(section).getByRole("button", { name: "Generate" });
  await userEvent.type(within(section).getByLabelText("Video link"), "https://youtu.be/abc");
  expect(go).toHaveProperty("disabled", true);
  await userEvent.click(within(section).getByLabelText(/I own this video/));
  await userEvent.click(within(section).getByLabelText("Douyin"));
  await userEvent.click(go);
  await waitFor(() => expect(sent).toHaveLength(1));
  expect(sent[0]).toMatchObject({ path: "generate", body: { url: "https://youtu.be/abc", platforms: ["wechat"], rights: true } });
});

it("still works after the server restarted with a new token", async () => {
  open("/discover");
  await userEvent.click(await button("Find videos"));
  await waitFor(() => expect(sent).toHaveLength(1));
  token = "two";
  await userEvent.click(await button("Find videos"));
  await waitFor(() => expect(sent).toHaveLength(2));
  expect(sent[1]!.token).toBe("two");
});

it("keeps what is typed while a running job refreshes the page", async () => {
  vi.useFakeTimers({ shouldAdvanceTime: true });
  const d = answers.discover as Record<string, unknown>;
  answers.discover = { ...d, running: [RUNNING] };
  open("/discover");
  await screen.findByText("Stage 2 of 8 · Transcribe");
  fireEvent.change(screen.getByLabelText("Topic"), { target: { value: "focus" } });
  answers.discover = { ...d, running: [{ ...RUNNING, progress: { ...RUNNING.progress, stage: 3, label: "Plan the edit" } }] };
  await act(() => vi.advanceTimersByTimeAsync(2500));
  await screen.findByText(/^Stage 3 of 8/);
  expect(screen.getByLabelText("Topic")).toHaveProperty("value", "focus");
});

it("shows the running job on every tab and opens its log", async () => {
  answers.jobs = { jobs: [DONE, RUNNING], total: 2, stats: [] };
  answers[`jobs/${RUNNING.id}/log`] = { running: false, text: "x", blocks: [{ kind: "lines", text: "cutting away" }] };
  open("/library");
  const now = await screen.findByRole("complementary", { name: "Now cutting" });
  expect(now.querySelectorAll(".is-cut")).toHaveLength(1);
  expect(now.querySelectorAll(".cr-film > span")).toHaveLength(8);
  await userEvent.click(within(now).getByRole("button", { name: /A talk.*Transcribe.*20%/ }));
  await screen.findByText("cutting away");
});

it("counts several running jobs and opens the list", async () => {
  answers.jobs = { jobs: [RUNNING, { ...RUNNING, id: "b", kind: "scout", progress: null }], total: 2, stats: [] };
  open("/library");
  const now = await screen.findByRole("complementary", { name: "Now cutting" });
  await userEvent.click(within(now).getByRole("button", { name: /\+1/ }));
  expect(location.pathname).toBe("/jobs");
});

it("says when the server is gone, keeps the page, and recovers", async () => {
  vi.useFakeTimers({ shouldAdvanceTime: true });
  const saved = answers.jobs;
  delete answers.jobs;
  open("/jobs");
  await screen.findByText(/Cannot reach Cutroo/);
  answers.jobs = saved;
  await act(() => vi.advanceTimersByTimeAsync(2500));
  await screen.findByText(/^No jobs yet/);
  expect(screen.queryByText(/Cannot reach Cutroo/)).toBeNull();
});

it("does not delete on a double click, only on a second thought", async () => {
  vi.useFakeTimers({ shouldAdvanceTime: true });
  answers.jobs = { jobs: [DONE], total: 1, stats: [] };
  open("/jobs");
  fireEvent.click(await button("Delete"));
  const again = await button("Click again to confirm");
  fireEvent.click(again);
  expect(sent).toHaveLength(0);
  await act(() => vi.advanceTimersByTimeAsync(700));
  fireEvent.click(again);
  await waitFor(() => expect(sent).toHaveLength(1));
  expect(sent[0]).toMatchObject({ method: "DELETE", path: `jobs/${DONE.id}` });
});

it("shows titles from the web as text", async () => {
  open("/library");
  expect((await screen.findByRole("link", { name: "Calm <b>leaders</b>" })).getAttribute("href")).toBe("https://youtu.be/abc");
  expect(await button("Generate")).toHaveProperty("disabled", true);
});

it("opens a video, switches platform and closes back to the list", async () => {
  open("/videos");
  await userEvent.click(await button("Open Road trip"));
  expect(location.pathname).toBe("/videos/road-trip");
  await screen.findByText("标题");
  await userEvent.click(screen.getByText("Douyin"));
  expect(screen.queryByText("标题")).toBeNull();
  await userEvent.click(screen.getByRole("button", { name: "Mark as published", description: "" }));
  await waitFor(() => expect(sent[0]).toMatchObject({ path: "videos/road-trip/published", body: { platform: "douyin", on: true } }));
  await userEvent.click(await button("Approve"));
  await waitFor(() => expect(sent[1]).toMatchObject({ path: "videos/road-trip/approve", body: { on: true } }));
  await userEvent.click(within(screen.getByRole("article")).getByRole("button", { name: "Videos" }));
  expect(location.pathname).toBe("/videos");
  expect(screen.queryByRole("article")).toBeNull();
  expect(document.activeElement).toBe(await button("Open Road trip"));
});

it("narrows the videos to those that wait for a review", async () => {
  answers.videos = {
    ...(answers.videos as object),
    videos: [VIDEO, { ...VIDEO, slug: "out", title: "Already out", published: true, status: "published" }],
  };
  open("/videos");
  await button("Open Already out");
  await userEvent.click(await button("To review"));
  expect(screen.queryByRole("button", { name: "Open Already out" })).toBeNull();
  await button("Open Road trip");
  await userEvent.click(await button("Published"));
  expect(screen.queryByRole("button", { name: "Open Road trip" })).toBeNull();
});

it("installs the missing skills with one click", async () => {
  answers.discover = { ...(answers.discover as object), skills_missing: true };
  open("/discover");
  await userEvent.click(await button("Install the skills"));
  await button("Install in Claude Code");
  await userEvent.click(await button("Install in Codex"));
  await waitFor(() => expect(sent[0]).toMatchObject({ path: "skills/install", body: { cli: "codex" } }));
});

it("finishes the setup of skills that lack their packages", async () => {
  answers.settings = { ...(answers.settings as object), skills: [{ name: "video-scout", repo: "video-scout", installed: true }] };
  open("/jobs");
  expect(screen.queryByRole("button", { name: "Install the skills" })).toBeNull();
  await userEvent.click(await button("Settings"));
  await userEvent.click(await button("Finish setup"));
  await waitFor(() => expect(sent[0]).toMatchObject({ path: "skills/install", body: {} }));
});

it("saves settings and switches the language", async () => {
  open("/jobs");
  await userEvent.click(await button("Settings"));
  await userEvent.click(await screen.findByLabelText(/Cinema/));
  await userEvent.selectOptions(screen.getByLabelText("AI tool"), "cursor");
  await screen.findByText(/^Cursor makes videos only/);
  await userEvent.selectOptions(screen.getByLabelText("Language"), "zh");
  await userEvent.selectOptions(screen.getByLabelText("Appearance"), "dark");
  expect(document.documentElement.dataset.theme).toBeUndefined();
  await userEvent.click(await button("Save"));
  await waitFor(() => expect(sent[0]).toMatchObject({ path: "settings", body: { cli: "cursor", layout: "cinema" } }));
  expect(sent[0]!.body).not.toHaveProperty("slack_webhook");
  await screen.findByText("设置已保存");
  expect(localStorage.getItem("cutroo.lang")).toBe("zh");
  expect(document.documentElement.dataset.theme).toBe("dark");
  expect(savedTheme()).toBe("dark");
});

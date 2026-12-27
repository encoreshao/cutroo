export type Params = Record<string, string | number>;
export interface Message {
  message: string;
  params: Params;
}

export type JobKind = "scout" | "generate" | "showcase";
export type JobState = "running" | "done" | "failed" | "stopped" | "no_output" | "incomplete";

export interface Job {
  id: string;
  kind: JobKind;
  key: string;
  state: JobState;
  started_at: string;
  started_ms: number | null;
  title: string | null;
  incomplete_reason: string | null;
  duration_secs: number | null;
  cost_usd: number | null;
  turns: number | null;
  progress: { stage: number; total: number; percent: number; label: string } | null;
  line: string | null;
}

export interface Run {
  id: string;
  generated_at: string;
  mode: string;
  query: string | null;
}

export interface Source {
  rank: number;
  title: string;
  url: string | null;
  usable_url: string | null;
  platform: string;
  channel: string;
  published: string | null;
  duration_s: number | null;
  score: number | null;
  grade: string | null;
  rationale: string;
  handoff_ready: boolean;
  segments: { start: string | null; end: string | null; idea: string }[];
  generated_slug: string | null;
  running_job: string | null;
}

export interface Discover {
  run: (Run & { sources: Source[] }) | null;
  latest: { topic: string | null; state: JobState | null; at: string } | null;
  library_count: number;
  skills_missing: boolean;
  running: Job[];
  layout: string;
  errors: string[];
  root: string;
}

export type LibraryEntry = Source & { run: Run };
export interface Library {
  entries: LibraryEntry[];
  errors: string[];
}

export interface Template {
  id: string;
  name: string;
  name_zh: string;
  description: string;
  cover: boolean;
  preview: boolean;
}
export interface Showcase {
  templates: Template[];
  default_template: string | null;
  voices: { name: string; language: string }[];
  cloned_voices_ready: boolean;
  voice_setup_script: string;
  running: Job[];
}

export interface PublishCopy {
  platform: string;
  title: string;
  caption: string;
  hashtags: string;
  published: boolean;
}
export interface Video {
  slug: string;
  title: string;
  source_url: string | null;
  created_at: string | null;
  video: string | null;
  cover: string | null;
  approved: boolean;
  published: boolean;
  status: "rendering" | "published" | "partly" | "approved" | "ready" | "no_file";
  copies: PublishCopy[];
  running_job: string | null;
  last_job: string | null;
}
export interface MissingVideo {
  slug: string;
  title: string;
  source_url: string | null;
  published: boolean;
}
export interface Videos {
  videos: Video[];
  missing: MissingVideo[];
  running: Job[];
  errors: string[];
  root: string;
}

export interface Jobs {
  jobs: Job[];
  total: number;
  stats: { kind: JobKind; runs: number; successful: number; average_secs: number | null; cost_usd: number }[];
}

export interface Log {
  running: boolean;
  text: string;
  blocks: { kind: "lines" | "agent" | "result"; text: string }[];
}

export interface Settings {
  cli: string;
  clis: string[];
  slack: boolean;
  layout: string;
  layouts: string[];
  layouts_supported: boolean;
  installers: string[];
  packages_ready: boolean;
  skills: { name: string; repo: string; installed: boolean }[];
}

/** A refusal from the server, or no answer at all. */
export class ApiError extends Error {
  constructor(
    readonly info: Message,
    readonly status = 0,
  ) {
    super(info.message);
  }
}

async function call<T>(path: string, init: RequestInit = {}): Promise<T> {
  let res: Response;
  try {
    res = await fetch(`/api/${path}`, { cache: "no-store", ...init });
  } catch (e) {
    if (e instanceof DOMException && e.name === "AbortError") throw e;
    throw new ApiError({ message: "Cannot reach Cutroo. Is it still running?", params: {} });
  }
  const body = await res.json().catch(() => null);
  if (res.ok && body !== null) return body as T;
  // The dev proxy answers 500 without a body while the server is down.
  const down = { message: "Cannot reach Cutroo. Is it still running?", params: {} };
  const odd = { message: "Something went wrong", params: {} };
  throw new ApiError(body?.error ?? (res.status >= 500 ? down : odd), res.status);
}

export const get = <T,>(path: string, signal?: AbortSignal) => call<T>(path, { signal });

let token: Promise<string> | null = null;
const session = () => {
  token ??= get<{ token: string }>("session").then((s) => s.token);
  token.catch(() => (token = null));
  return token;
};

/** Change something. The token is new for every run of the server, so a refusal is tried
 *  once more with a fresh one: nothing was done the first time. */
export async function send<T = Message>(method: "POST" | "DELETE", path: string, body: unknown = {}): Promise<T> {
  const attempt = async () =>
    call<T>(path, {
      method,
      headers: { "content-type": "application/json", "x-cutroo-token": await session() },
      body: JSON.stringify(body),
    });
  try {
    return await attempt();
  } catch (e) {
    if (!(e instanceof ApiError) || e.status !== 403) throw e;
    token = null;
    return attempt();
  }
}

const enc = encodeURIComponent;
export const mediaUrl = (slug: string, file: string) => `/api/media/${enc(slug)}/${enc(file)}`;
export const templateUrl = (id: string, kind: "cover" | "preview") => `/api/templates/${enc(id)}/${kind}`;
export const videoPath = (slug: string) => `videos/${enc(slug)}`;
export const jobPath = (id: string) => `jobs/${enc(id)}`;

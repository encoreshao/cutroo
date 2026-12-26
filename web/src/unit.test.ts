import { describe, expect, it, vi } from "vitest";
import type { LibraryEntry } from "./api";
import { parsePath } from "./App";
import { clock, day, duration, joined, matches } from "./format";
import { initialLang, translate } from "./i18n";
import fr from "./locales/fr.json";
import ja from "./locales/ja.json";
import zh from "./locales/zh.json";
import { allMessages } from "./messages";
import { passes } from "./library";
import { wholeFile } from "./videos";

describe("formatting", () => {
  it("writes durations and lengths", () => {
    expect([45, 200, 3900].map(duration)).toEqual(["45s", "3m 20s", "1h 05m"]);
    expect([5, 245, 3723].map(clock)).toEqual(["0:05", "4:05", "1:02:03"]);
  });
  it("keeps a date that is not a timestamp", () => {
    expect(day("last week")).toBe("last week");
  });
  it("joins without empty or repeated parts", () => {
    expect(joined(["TED", null, "", "ted", "2024"])).toBe("TED · 2024");
  });
});

describe("video search", () => {
  it("finds letters in order, accents and links", () => {
    expect(matches("rd trp", "Road trip", null)).toBe(true);
    expect(matches("cafe", "Le Café", null)).toBe(true);
    expect(matches("youtu.be", "Road trip", "https://youtu.be/abc")).toBe(true);
    expect(matches("  ", "Road trip", null)).toBe(true);
    expect(matches("pirt", "Road trip", null)).toBe(false);
  });
});

describe("library filters", () => {
  const e = {
    title: "Calm leaders", channel: "TED", platform: "YouTube", grade: "Good", rationale: "", generated_slug: null,
    run: { query: "leadership" },
  } as unknown as LibraryEntry;
  const none = { q: "", platform: "", grade: "", status: "" } as const;
  it("combines search, platform, grade and status", () => {
    expect(passes(none, e)).toBe(true);
    expect(passes({ ...none, q: "LEADERSHIP", platform: "YouTube", grade: "Good", status: "new" }, e)).toBe(true);
    expect(passes({ ...none, status: "generated" }, e)).toBe(false);
    expect(passes({ ...none, grade: "Excellent" }, e)).toBe(false);
  });
});

describe("addresses", () => {
  it("opens tabs and videos", () => {
    expect(parsePath("/")).toEqual({ tab: "discover", slug: null });
    expect(parsePath("/nope")).toEqual({ tab: "discover", slug: null });
    expect(parsePath("/constructor")).toEqual({ tab: "discover", slug: null });
    expect(parsePath("/videos/a%20b")).toEqual({ tab: "videos", slug: "a b" });
    expect(parsePath("/videos/%E0%A4%A")).toEqual({ tab: "videos", slug: null });
  });
});

describe("translations", () => {
  const keys = allMessages(`${import.meta.dirname}/..`);
  const holes = (s: string) => [...s.matchAll(/\{\w+\}/g)].map(String).sort();
  it("reads the sources", () => {
    expect(keys.length).toBeGreaterThan(200);
    expect(keys).toContain("Fetch the source");
    expect(keys).toContain("A job for this video is already running");
  });
  it.each(Object.entries({ zh, ja, fr }))("%s has every message and only those", (_, catalog) => {
    expect(Object.keys(catalog).sort()).toEqual(keys);
    for (const [key, text] of Object.entries(catalog)) expect(holes(text), key).toEqual(holes(key));
  });
  it("fills in placeholders and keeps unknown ones", () => {
    expect(translate("en", "{count} runs, {x}", { count: 2 })).toBe("2 runs, {x}");
  });
  it("prefers the saved language, then the browser's", () => {
    vi.stubGlobal("navigator", { languages: ["de-DE", "fr-CA"] });
    expect(initialLang()).toBe("fr");
    localStorage.setItem("cutroo.lang", "ja");
    expect(initialLang()).toBe("ja");
  });
});

it("puts a video together from byte ranges", async () => {
  const bytes = "0123456789";
  const seen: string[] = [];
  vi.stubGlobal("fetch", async (_: string, init: RequestInit) => {
    const range = new Headers(init.headers).get("range")!;
    seen.push(range);
    const at = Number(/\d+/.exec(range)![0]);
    const part = bytes.slice(at, at + 4);
    return new Response(part, { status: 206, headers: { "content-range": `bytes ${at}-${at + part.length - 1}/10` } });
  });
  const blob = await wholeFile("/x");
  expect(blob.size).toBe(10);
  expect(seen).toEqual(["bytes=0-", "bytes=4-", "bytes=8-"]);
});

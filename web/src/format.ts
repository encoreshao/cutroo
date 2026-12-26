const two = (n: number) => String(n).padStart(2, "0");

/** `45s`, `3m 20s`, `1h 05m`. */
export function duration(secs: number): string {
  if (secs >= 3600) return `${Math.floor(secs / 3600)}h ${two(Math.floor((secs % 3600) / 60))}m`;
  if (secs >= 60) return `${Math.floor(secs / 60)}m ${two(secs % 60)}s`;
  return `${secs}s`;
}

/** A video's length: `4:05`, `1:02:03`. */
export function clock(secs: number): string {
  const [h, m, s] = [Math.floor(secs / 3600), Math.floor((secs % 3600) / 60), secs % 60];
  return h ? `${h}:${two(m)}:${two(s)}` : `${m}:${two(s)}`;
}

export const cost = (usd: number) => `$${usd.toFixed(2)}`;

/** A timestamp in the reader's own time zone; anything else as it is. */
export function when(stamp: string | null): string {
  if (!stamp) return "";
  const d = new Date(stamp);
  if (!/^\d{4}-\d\d-\d\dT/.test(stamp) || Number.isNaN(d.getTime())) return stamp;
  return `${day(stamp)} ${two(d.getHours())}:${two(d.getMinutes())}`;
}

export function day(stamp: string): string {
  const d = new Date(stamp);
  if (!/^\d{4}-\d\d-\d\dT/.test(stamp) || Number.isNaN(d.getTime())) return stamp;
  return `${d.getFullYear()}-${two(d.getMonth() + 1)}-${two(d.getDate())}`;
}

/** Non-empty parts in one line, without repeating one (a channel that is also the platform). */
export function joined(parts: (string | null | undefined | false)[]): string {
  const seen = new Map<string, string>();
  for (const p of parts) if (p && !seen.has(p.toLowerCase())) seen.set(p.toLowerCase(), p);
  return [...seen.values()].join(" · ");
}

const fold = (s: string) => s.normalize("NFKD").replace(/[\u0300-\u036f]/g, "").toLowerCase();

/** Every typed word must be in the name fuzzily (its letters in order: "rd trp" finds
 *  "Road trip") or be part of the link. */
export function matches(query: string, name: string, link: string | null): boolean {
  const [title, url] = [fold(name), (link ?? "").toLowerCase()];
  const fuzzy = (word: string) => {
    let at = 0;
    for (const c of word) {
      at = title.indexOf(c, at) + 1;
      if (at === 0) return false;
    }
    return true;
  };
  return fold(query)
    .split(/\s+/)
    .filter(Boolean)
    .every((w) => fuzzy(w) || url.includes(w));
}

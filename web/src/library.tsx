import { useState } from "react";
import type { Library, LibraryEntry } from "./api";
import { day } from "./format";
import { useAct } from "./hooks";
import { msg, useT } from "./i18n";
import { SourceTitle, sourceMeta } from "./discover";
import { Empty, Errors, Go, Icon, Pill, Section, StopButton } from "./ui";

/** Rows shown at once; search and filters narrow the rest. */
const SHOWN = 200;
const STATUS = { "": msg("All"), new: msg("New"), generated: msg("Generated") };

export interface Filter {
  q: string;
  platform: string;
  grade: string;
  status: keyof typeof STATUS;
}
const NONE: Filter = { q: "", platform: "", grade: "", status: "" };

export function passes(f: Filter, e: LibraryEntry): boolean {
  if (f.platform && e.platform !== f.platform) return false;
  if (f.grade && e.grade !== f.grade) return false;
  if (f.status && (f.status === "generated") !== !!e.generated_slug) return false;
  const q = f.q.trim().toLowerCase();
  return [e.title, e.channel, e.platform, e.rationale, e.run.query ?? ""].some((s) => s.toLowerCase().includes(q));
}

const distinct = (values: (string | null)[]) => [...new Set(values.filter((v): v is string => !!v))].sort();

function Row({ e, rights }: { e: LibraryEntry; rights: boolean }) {
  const t = useT();
  const { act, busy } = useAct();
  const generate = (label: string, style: string) => (
    <button
      type="button"
      className={`cr-btn ${style} cr-btn-small`}
      disabled={!rights || busy}
      title={rights ? undefined : t("Confirm the rights at the top of the list first")}
      onClick={() => act("POST", "generate", { url: e.usable_url, rights })}
    >
      {label}
    </button>
  );
  const tone = e.grade === "Excellent" ? "ok" : e.grade === "Good" ? "accent" : "neutral";
  return (
    <li className="cr-lib-row">
      <div className="cr-lib-main">
        <div className="cr-lib-title">
          <span className="cr-lib-name">
            <SourceTitle s={e} />
          </span>
          {e.grade && <Pill tone={tone}>{e.score === null ? e.grade : `${e.grade} ${Math.round(e.score)}`}</Pill>}
          {e.generated_slug && (
            <span className="cr-lib-done">
              <Icon name="check_circle" /> {t("Generated")}
            </span>
          )}
        </div>
        <div className="cr-lib-meta">{sourceMeta(e)}</div>
        <div className="cr-lib-found">
          {t("Found {when} · {run}", { when: day(e.run.generated_at), run: e.run.query ?? t("Topic-free discovery") })}
        </div>
      </div>
      <div className="cr-lib-actions">
        {e.running_job ? (
          <>
            <Pill tone="accent">{t("Rendering")}</Pill>
            <StopButton jobId={e.running_job} />
          </>
        ) : e.generated_slug ? (
          <>
            <Go to={`/videos/${encodeURIComponent(e.generated_slug)}`} className="cr-btn cr-btn-primary cr-btn-small">
              {t("View")}
            </Go>
            {generate(t("Regenerate"), "cr-btn-plain")}
          </>
        ) : (
          e.usable_url && generate(t("Generate"), "cr-btn-primary")
        )}
      </div>
    </li>
  );
}

export function LibraryTab({ data }: { data: Library }) {
  const t = useT();
  const [f, setF] = useState<Filter>(NONE);
  const [rights, setRights] = useState(false);
  if (!data.entries.length) {
    return (
      <>
        <Section title={t("Library")}>
          <Empty>{t("Nothing discovered yet. Find videos on the Discover tab and every result is kept here.")}</Empty>
        </Section>
        <Errors errors={data.errors} />
      </>
    );
  }
  const shown = data.entries.filter((e) => passes(f, e));
  const select = (key: "platform" | "grade", label: string, all: string) => (
    <select className="cr-select" aria-label={label} value={f[key]} onChange={(e) => setF({ ...f, [key]: e.target.value })}>
      <option value="">{all}</option>
      {distinct(data.entries.map((e) => e[key])).map((v) => (
        <option key={v}>{v}</option>
      ))}
    </select>
  );
  return (
    <>
      <div className="cr-surface">
        <div className="cr-filters">
          <label className="cr-search-field">
            <Icon name="search" />
            <input
              type="search"
              value={f.q}
              onChange={(e) => setF({ ...f, q: e.target.value })}
              placeholder={t("Search title, channel or topic")}
              aria-label={t("Search")}
            />
          </label>
          {select("platform", t("Platform"), t("All platforms"))}
          {select("grade", t("Grade"), t("All grades"))}
        </div>
        <div className="cr-toolbar-row">
          <div className="cr-segmented" role="group" aria-label={t("Status")}>
            {Object.entries(STATUS).map(([value, label]) => (
              <button
                key={value}
                type="button"
                className={`cr-segment ${f.status === value ? "is-active" : ""}`}
                aria-pressed={f.status === value}
                onClick={() => setF({ ...f, status: value as Filter["status"] })}
              >
                {t(label)}
              </button>
            ))}
          </div>
          <span className="cr-toolbar-count">
            {(f.q || f.platform || f.grade || f.status) && (
              <button type="button" className="cr-link" onClick={() => setF(NONE)}>
                {t("Clear filters")}
              </button>
            )}
            <span className="cr-meta">{t("{shown} of {total} videos", { shown: shown.length, total: data.entries.length })}</span>
          </span>
        </div>
      </div>
      {shown.length ? (
        <ul className="cr-list">
          <li className="cr-lib-switch-row">
            <label className="cr-switch cr-switch-row">
              <span>{t("I own these videos or have permission to reuse them")}</span>
              <input type="checkbox" checked={rights} onChange={(e) => setRights(e.target.checked)} />
              <span className="cr-switch-track" aria-hidden="true" />
            </label>
          </li>
          {shown.slice(0, SHOWN).map((e) => (
            <Row key={e.usable_url ?? `${e.run.id} ${e.rank}`} e={e} rights={rights} />
          ))}
        </ul>
      ) : (
        <Empty>{t("No videos match these filters.")}</Empty>
      )}
      <Errors errors={data.errors} />
    </>
  );
}

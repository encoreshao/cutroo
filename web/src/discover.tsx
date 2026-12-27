import { useState } from "react";
import type { Discover, Source } from "./api";
import { clock, joined, when } from "./format";
import { useAct, useShell } from "./hooks";
import { useT } from "./i18n";
import { JobPill, RunningJobs } from "./jobs";
import { LAYOUTS } from "./layouts";
import {
  DEFAULT_PLATFORMS, Empty, Errors, Go, Icon, Pill, PlatformPicker, RightsCheck, Section, StopButton,
} from "./ui";
import { RecentVideos } from "./videos";

/** Ask for the rights, then generate a short from `url`. */
function GenerateForm({ url }: { url: string }) {
  const t = useT();
  const { act, busy } = useAct();
  const [rights, setRights] = useState(false);
  return (
    <div className="cr-item-actions">
      <RightsCheck label={t("I own this video or have permission to reuse it")} on={rights} onChange={setRights} />
      <button
        type="button"
        className="cr-btn cr-btn-primary"
        disabled={!rights || busy}
        onClick={() => act("POST", "generate", { url, rights })}
      >
        <Icon name="video" /> {t("Generate")}
      </button>
    </div>
  );
}

const Segment = ({ s }: { s: Source["segments"][number] }) => (
  <li>
    {s.start && <span className="cr-time">{s.end ? `${s.start}–${s.end}` : s.start}</span>}
    <span>{s.idea}</span>
  </li>
);

export function SourceTitle({ s }: { s: Source }) {
  const t = useT();
  const title = s.title || t("Untitled");
  if (!s.url) return <>{title}</>;
  return (
    <a href={s.url} target="_blank" rel="noopener noreferrer">
      {title}
    </a>
  );
}
export const sourceMeta = (s: Source) =>
  joined([s.channel, s.platform, s.published, s.duration_s !== null && clock(s.duration_s)]);

function SourceItem({ s }: { s: Source }) {
  const t = useT();
  const [open, setOpen] = useState(false);
  const { segments } = s;
  const ideas = segments.length > 0 && (
    <div className="cr-field">
      <div className="cr-label">{t("Suggested segments")}</div>
      <ul className="cr-segments">
        {segments.map((g, i) => (
          <Segment key={i} s={g} />
        ))}
      </ul>
    </div>
  );
  return (
    <li className="cr-item">
      <span className="cr-rank">{s.rank}</span>
      <div className="cr-item-main">
        <h3 className="cr-title">
          <SourceTitle s={s} />
        </h3>
        <div className="cr-badges">
          <span className="cr-meta">{sourceMeta(s)}</span>
          {(s.grade || s.score !== null) && (
            <span className="cr-badge">{joined([s.grade, s.score !== null && s.score.toFixed(1)])}</span>
          )}
          {s.generated_slug ? (
            <Pill tone="ok">{t("Generated")}</Pill>
          ) : (
            s.handoff_ready && <Pill tone="ok">{t("Ready to generate")}</Pill>
          )}
        </div>
        {s.rationale && <p className="cr-rationale">{s.rationale}</p>}
      </div>
      <div className="cr-row-actions">
        {s.running_job ? (
          <>
            <Pill tone="accent">{t("Rendering")}</Pill>
            <StopButton jobId={s.running_job} />
          </>
        ) : (
          <>
            {s.generated_slug && (
              <Go to={`/videos/${encodeURIComponent(s.generated_slug)}`} className="cr-btn cr-btn-soft">
                {t("View")}
              </Go>
            )}
            {s.usable_url && (
              <button
                type="button"
                className={`cr-btn ${s.generated_slug || open ? "" : "cr-btn-soft"}`}
                aria-expanded={open}
                onClick={() => setOpen(!open)}
              >
                {open ? t("Cancel") : s.generated_slug ? t("Regenerate") : t("Generate")}
              </button>
            )}
          </>
        )}
      </div>
      {(open || !s.usable_url || s.running_job) && (ideas || open) && (
        <div className="cr-item-more">
          {ideas}
          {open && !s.running_job && s.usable_url && <GenerateForm url={s.usable_url} />}
        </div>
      )}
    </li>
  );
}

function FindVideos({ latest }: { latest: Discover["latest"] }) {
  const t = useT();
  const { act, busy } = useAct();
  const [query, setQuery] = useState("");
  const topic = latest?.topic?.trim() || t("Topic-free discovery");
  return (
    <section className="cr-tile is-topic">
      <h2>{t("Find a good talk")}</h2>
      <p>{t("Leave it empty and Cutroo picks for you")}</p>
      <form
        className="cr-tile-field"
        onSubmit={async (e) => {
          e.preventDefault();
          if (await act("POST", "scout", { query })) setQuery("");
        }}
      >
        <Icon name="search" />
        <input
          value={query}
          maxLength={500}
          onChange={(e) => setQuery(e.target.value)}
          placeholder={t("Topic, for example leadership")}
          aria-label={t("Topic")}
        />
        <button type="submit" className="cr-btn" disabled={busy}>
          {t("Find videos")}
        </button>
      </form>
      {latest && (
        <div className="cr-latest-topic">
          <span>{t("Latest topic")}</span>
          <strong title={topic}>{topic}</strong>
          {latest.state && <JobPill state={latest.state} kind="scout" />}
          <span>{when(latest.at)}</span>
        </div>
      )}
    </section>
  );
}

function FromLink({ layout }: { layout: string }) {
  const t = useT();
  const { openSettings } = useShell();
  const { act, busy } = useAct();
  const [url, setUrl] = useState("");
  const [platforms, setPlatforms] = useState(DEFAULT_PLATFORMS);
  const [rights, setRights] = useState(false);
  return (
    <section className="cr-tile is-link">
      <h2>{t("Turn a link into a short")}</h2>
      <p>{t("YouTube, TED, X, Vimeo and more")}</p>
      <form
        onSubmit={async (e) => {
          e.preventDefault();
          if (await act("POST", "generate", { url, platforms, rights })) {
            setUrl("");
            setRights(false);
          }
        }}
      >
        <div className="cr-tile-field">
          <Icon name="link" />
          <input
            type="text"
            inputMode="url"
            autoComplete="off"
            spellCheck={false}
            required
            value={url}
            onChange={(e) => setUrl(e.target.value)}
            placeholder={t("Paste a video link")}
            aria-label={t("Video link")}
          />
          <button type="submit" className="cr-btn" disabled={!rights || busy}>
            {t("Generate")}
          </button>
        </div>
        {url.trim() && (
          <div className="cr-tile-more">
            <RightsCheck label={t("I own this video or have permission to reuse it")} on={rights} onChange={setRights} />
            <PlatformPicker picked={platforms} onChange={setPlatforms} />
            <div className="cr-layout-hint">
              <span className="cr-muted">{t("Video layout: {name}", { name: t(LAYOUTS[layout]?.name ?? layout) })}</span>
              <button type="button" className="cr-btn cr-btn-small" onClick={openSettings}>
                {t("Change")}
              </button>
            </div>
          </div>
        )}
      </form>
    </section>
  );
}

export function DiscoverTab({ data }: { data: Discover }) {
  const t = useT();
  const { openSettings } = useShell();
  const { run } = data;
  return (
    <>
      {data.skills_missing && (
        <section className="cr-setup" aria-label={t("Finish setup")}>
          <Icon name="warning" />
          <p>{t("Cutroo needs a few skills before it can find or make videos.")}</p>
          <button type="button" className="cr-btn cr-btn-primary" onClick={openSettings}>
            {t("Install the skills")}
          </button>
        </section>
      )}
      <div className="cr-tiles">
        <FromLink layout={data.layout} />
        <FindVideos latest={data.latest} />
      </div>
      <RunningJobs title={t("Running jobs")} jobs={data.running} />
      <Errors errors={data.errors} />
      {run ? (
        <Section
          title={run.query ? t("Search: {query}", { query: run.query }) : t("Topic-free discovery")}
          aside={<span className="cr-meta">{joined([when(run.generated_at), run.mode])}</span>}
        >
          {run.sources.length ? (
            <ol className="cr-list">
              {run.sources.map((s) => (
                <SourceItem key={`${run.id} ${s.rank} ${s.url}`} s={s} />
              ))}
            </ol>
          ) : (
            <Empty>{t("This run found no videos.")}</Empty>
          )}
          <p className="cr-muted">
            <Go to="/library">{t("All discovered videos ({count})", { count: data.library_count })}</Go>
          </p>
        </Section>
      ) : (
        <Section title={t("Scout runs")}>
          <Empty>
            {t(
              "No video-scout catalogs yet. Find videos above, or run the video-scout skill in Claude Code; catalogs in {path} show up here.",
              { path: data.root },
            )}
          </Empty>
        </Section>
      )}
      <RecentVideos />
    </>
  );
}

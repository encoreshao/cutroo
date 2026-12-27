import { useState } from "react";
import type { Discover, Source } from "./api";
import { clock, joined, when } from "./format";
import { useAct, useShell } from "./hooks";
import { useT } from "./i18n";
import { JobPill, RunningJobs } from "./jobs";
import { LAYOUTS } from "./layouts";
import {
  DEFAULT_PLATFORMS, Empty, Errors, Go, Icon, Muted, Pill, PlatformPicker, RightsCheck, Section, StopButton,
} from "./ui";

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
  const [again, setAgain] = useState(false);
  const head = (
    <>
      <span className="cr-rank">{s.rank}</span>
      <div className="cr-item-main">
        <h3 className="cr-title">
          <SourceTitle s={s} />
        </h3>
        <div className="cr-meta">{sourceMeta(s)}</div>
        {!s.generated_slug && (
          <div className="cr-badges">
            {(s.grade || s.score !== null) && (
              <span className="cr-badge">{joined([s.grade, s.score !== null && s.score.toFixed(1)])}</span>
            )}
            {s.handoff_ready && <Pill tone="ok">{t("Ready to generate")}</Pill>}
          </div>
        )}
      </div>
    </>
  );
  if (s.generated_slug && !s.running_job) {
    return (
      <li className="cr-item cr-item-done">
        <div className="cr-item-head">
          {head}
          <div className="cr-row-actions">
            <Pill tone="ok">{t("Generated")}</Pill>
            <Go to={`/videos/${encodeURIComponent(s.generated_slug)}`} className="cr-btn cr-btn-primary cr-btn-small">
              {t("View")}
            </Go>
            <button type="button" className="cr-btn cr-btn-plain cr-btn-small" aria-expanded={again} onClick={() => setAgain(!again)}>
              {t("Regenerate")}
            </button>
          </div>
        </div>
        {again && s.usable_url && <GenerateForm url={s.usable_url} />}
      </li>
    );
  }
  return (
    <li className="cr-item">
      <div className="cr-item-head">{head}</div>
      {(s.rationale || s.segments.length > 0) && (
        <div className="cr-item-body">
          {s.rationale && (
            <div className="cr-why">
              <div className="cr-label">{t("Why it's worth your time")}</div>
              <p className="cr-rationale">{s.rationale}</p>
            </div>
          )}
          {s.segments.length > 0 && (
            <div className="cr-segments-block">
              <div className="cr-label">{t("Suggested segments")}</div>
              <ul className="cr-segments">
                {s.segments.slice(0, 2).map((g, i) => (
                  <Segment key={i} s={g} />
                ))}
              </ul>
              {s.segments.length > 2 && (
                <details className="cr-more">
                  <summary>{t("More segments ({count})", { count: s.segments.length - 2 })}</summary>
                  <ul className="cr-segments">
                    {s.segments.slice(2).map((g, i) => (
                      <Segment key={i} s={g} />
                    ))}
                  </ul>
                </details>
              )}
            </div>
          )}
        </div>
      )}
      {s.running_job ? (
        <div className="cr-item-actions">
          <Pill tone="accent">{t("Rendering")}</Pill>
          <StopButton jobId={s.running_job} />
        </div>
      ) : (
        s.usable_url && <GenerateForm url={s.usable_url} />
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
    <Section title={t("Find videos")}>
        <Muted>
          {t("Runs the video-scout skill in the background. Leave the topic empty to let it pick worthwhile videos.")}
        </Muted>
        <form
          className="cr-search"
          onSubmit={async (e) => {
            e.preventDefault();
            if (await act("POST", "scout", { query })) setQuery("");
          }}
        >
          <input
            className="cr-input"
            value={query}
            maxLength={500}
            onChange={(e) => setQuery(e.target.value)}
            placeholder={t("Topic, for example leadership")}
            aria-label={t("Topic")}
          />
          <button type="submit" className="cr-btn cr-btn-primary" disabled={busy}>
            <Icon name="search" /> {t("Find videos")}
          </button>
        </form>
        {latest && (
          <div className="cr-latest-topic">
            <span className="cr-latest-label">{t("Latest topic")}</span>
            <strong title={topic}>{topic}</strong>
            {latest.state && <JobPill state={latest.state} kind="scout" />}
            <span className="cr-meta">{when(latest.at)}</span>
          </div>
        )}
    </Section>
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
    <Section title={t("Generate from a link")}>
        <Muted>
          {t("Works with YouTube, TED, X, Vimeo and most other public video pages. Playback and tracking parameters are removed for you.")}
        </Muted>
        <form
          className="cr-link-form"
          onSubmit={async (e) => {
            e.preventDefault();
            if (await act("POST", "generate", { url, platforms, rights })) {
              setUrl("");
              setRights(false);
            }
          }}
        >
          <div className="cr-search">
            <div className="cr-search-field">
              <Icon name="link" />
              <input
                type="text"
                inputMode="url"
                autoComplete="off"
                spellCheck={false}
                required
                value={url}
                onChange={(e) => setUrl(e.target.value)}
                placeholder={t("Paste a video link, for example https://www.youtube.com/watch?v=...")}
                aria-label={t("Video link")}
              />
            </div>
          </div>
          <PlatformPicker picked={platforms} onChange={setPlatforms} />
          <div className="cr-layout-hint">
            <span className="cr-muted">{t("Video layout: {name}", { name: t(LAYOUTS[layout]?.name ?? layout) })}</span>
            <button type="button" className="cr-btn cr-btn-plain cr-btn-small" onClick={openSettings}>
              {t("Change")}
            </button>
          </div>
          <div className="cr-item-actions cr-link-actions">
            <RightsCheck label={t("I own this video or have permission to reuse it")} on={rights} onChange={setRights} />
            <button type="submit" className="cr-btn cr-btn-primary" disabled={!rights || busy}>
              <Icon name="video" /> {t("Generate")}
            </button>
          </div>
        </form>
    </Section>
  );
}

export function DiscoverTab({ data }: { data: Discover }) {
  const t = useT();
  const { run } = data;
  const [fromLink, setFromLink] = useState(false);
  const sources = run?.sources ?? [];
  // The best result gets a card of its own until it has a video.
  const lead = sources[0] && !sources[0].generated_slug ? 1 : 0;
  const list = (part: Source[], className: string) =>
    part.length > 0 && (
      <ol className={className}>
        {part.map((s) => (
          <SourceItem key={`${run?.id} ${s.rank} ${s.url}`} s={s} />
        ))}
      </ol>
    );
  return (
    <div className="cr-split">
      <div className="cr-side">
        <div className="cr-surface cr-composer">
          <div className="cr-segmented" role="group" aria-label={t("Start from")}>
            <button type="button" className="cr-segment" aria-pressed={!fromLink} onClick={() => setFromLink(false)}>
              {t("A topic")}
            </button>
            <button type="button" className="cr-segment" aria-pressed={fromLink} onClick={() => setFromLink(true)}>
              {t("A link")}
            </button>
          </div>
          <div hidden={fromLink}>
            <FindVideos latest={data.latest} />
          </div>
          <div hidden={!fromLink}>
            <FromLink layout={data.layout} />
          </div>
        </div>
        <RunningJobs title={t("Running jobs")} jobs={data.running} />
        <Errors errors={data.errors} />
      </div>
      <div className="cr-main">
        {run ? (
          <Section
            title={run.query ? t("Search: {query}", { query: run.query }) : t("Topic-free discovery")}
            aside={<span className="cr-meta">{joined([when(run.generated_at), run.mode])}</span>}
          >
            {!sources.length && <Empty>{t("This run found no videos.")}</Empty>}
            {list(sources.slice(0, lead), "cr-list cr-lead")}
            {list(sources.slice(lead), "cr-list cr-results")}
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
      </div>
    </div>
  );
}

import { useEffect, useState } from "react";
import { type Job, type JobKind, type Jobs, jobPath } from "./api";
import { cost, duration, joined, when } from "./format";
import { useAct, useData, useShell } from "./hooks";
import { msg, useT } from "./i18n";
import { ConfirmButton, Empty, Icon, Muted, Pill, Section, StopButton, type Tone } from "./ui";

const KIND: Record<JobKind, string> = {
  scout: msg("Find videos"),
  generate: msg("Generate"),
  showcase: msg("Showcase"),
};
const STATS: Record<JobKind, string> = {
  scout: msg("Find videos"),
  generate: msg("Generate video"),
  showcase: msg("Showcase video"),
};
const STATE: Record<string, [Tone, string]> = {
  running: ["accent", msg("Running")],
  done: ["ok", msg("Done")],
  failed: ["error", msg("Failed")],
  stopped: ["neutral", msg("Stopped")],
  incomplete: ["error", msg("Incomplete")],
};

export function JobPill({ state, kind }: { state: string; kind: JobKind }) {
  const t = useT();
  // A clean exit that left nothing behind says so instead of Done.
  const nothing: [Tone, string] = ["error", kind === "scout" ? msg("No results") : msg("No video produced")];
  const [tone, label] = state === "no_output" ? nothing : (STATE[state] ?? ["neutral", state]);
  return <Pill tone={tone}>{t(label)}</Pill>;
}

function Elapsed({ since }: { since: number }) {
  const t = useT();
  const [now, setNow] = useState(Date.now);
  useEffect(() => {
    const timer = setInterval(() => setNow(Date.now()), 1000);
    return () => clearInterval(timer);
  }, []);
  const secs = Math.max(0, Math.floor((now - since) / 1000));
  return <div className="cr-elapsed">{t("Running for {time}", { time: duration(secs) })}</div>;
}

function Progress({ job }: { job: Job }) {
  const t = useT();
  const p = job.progress;
  const text = p
    ? t("Stage {stage} of {total} · {label}", { stage: p.stage, total: p.total, label: t(p.label) })
    : t("Getting started");
  const percent = p?.percent ?? 0;
  return (
    <div className="cr-progress">
      <div className="cr-progress-head">
        <span>{text}</span>
        <span className="cr-progress-pct">{percent}%</span>
      </div>
      <div className="cr-progress-bar" role="progressbar" aria-valuemin={0} aria-valuemax={100} aria-valuenow={percent} aria-label={text}>
        <span style={{ width: `${percent}%` }} />
      </div>
    </div>
  );
}

export function LogButton({ jobId }: { jobId: string }) {
  const t = useT();
  const { openLog } = useShell();
  return (
    <button type="button" className="cr-btn cr-btn-plain" onClick={() => openLog(jobId)}>
      <Icon name="description" /> {t("View log")}
    </button>
  );
}

export function JobRow({ job }: { job: Job }) {
  const t = useT();
  const { act, busy } = useAct();
  const running = job.state === "running";
  const facts = [
    when(job.started_at),
    !running && job.duration_secs !== null && t("Took {time}", { time: duration(job.duration_secs) }),
    !running && job.cost_usd !== null && cost(job.cost_usd),
    !running && job.turns !== null && t("{count} turns", { count: job.turns }),
  ].filter((f): f is string => !!f);
  return (
    <li className="cr-row cr-job" data-state={job.state}>
      <span className="cr-job-ico" aria-hidden="true">
        <Icon name={job.kind === "scout" ? "search" : "video"} />
      </span>
      <div className="cr-row-main">
        <div className="cr-row-title">
          <strong>{t(KIND[job.kind])}</strong> <JobPill state={job.state} kind={job.kind} />
        </div>
        {job.title && <div className="cr-row-name">{job.title}</div>}
        {job.state === "incomplete" && (
          <div className="cr-job-note">
            {job.incomplete_reason
              ? t("The agent says it is not finished: {reason}", { reason: job.incomplete_reason })
              : t("The agent says the video still needs work.")}
          </div>
        )}
        <div className="cr-job-key" title={job.key}>
          {job.key}
        </div>
        <div className="cr-job-facts">
          {facts.map((f) => (
            <span key={f}>{f}</span>
          ))}
        </div>
        {running && (
          <>
            {job.started_ms !== null && <Elapsed since={job.started_ms} />}
            <Progress job={job} />
            <div className="cr-status">{job.line || t("Starting…")}</div>
          </>
        )}
      </div>
      <div className="cr-row-actions">
        <LogButton jobId={job.id} />
        {running && <StopButton jobId={job.id} />}
        {!running && job.kind !== "scout" && job.state !== "done" && (
          <button type="button" className="cr-btn cr-btn-plain" disabled={busy} onClick={() => act("POST", `${jobPath(job.id)}/retry`)}>
            <Icon name="refresh" /> {t("Retry")}
          </button>
        )}
        {!running && <ConfirmButton icon="delete" label={t("Delete")} onConfirm={() => act("DELETE", jobPath(job.id))} />}
      </div>
    </li>
  );
}

/** The running job above the tab bar, on every tab: a filmstrip with one frame per stage. */
export function NowCutting() {
  const t = useT();
  const { openLog, go } = useShell();
  const { data } = useData<Jobs>("jobs", (d) => d.jobs.some((j) => j.state === "running"));
  const running = data?.jobs.filter((j) => j.state === "running") ?? [];
  const job = running[0];
  if (!job) return null;
  const { stage, total, percent, label } = job.progress ?? { stage: 0, total: 9, percent: 0, label: msg("Getting started") };
  return (
    <aside aria-label={t("Now cutting")}>
      <button type="button" className="cr-now" onClick={() => (running.length > 1 ? go("/jobs") : openLog(job.id))}>
        <span className="cr-now-text">
          <strong>{job.title || (job.kind === "scout" ? t(KIND.scout) : job.key)}</strong>
          <span>{t(label)}</span>
        </span>
        <span className="cr-now-pct">{percent}%</span>
        {running.length > 1 && <span className="cr-now-more">+{running.length - 1}</span>}
        <span className="cr-film" aria-hidden="true">
          {Array.from({ length: total }, (_, i) => (
            <span key={i} className={i + 1 < stage ? "is-cut" : i + 1 === stage ? "is-cutting" : undefined} />
          ))}
        </span>
      </button>
    </aside>
  );
}

export function RunningJobs({ title, jobs }: { title: string; jobs: Job[] }) {
  if (!jobs.length) return null;
  return (
    <Section title={title}>
      <ul className="cr-list">
        {jobs.map((j) => (
          <JobRow key={j.id} job={j} />
        ))}
      </ul>
    </Section>
  );
}

export function JobsTab({ data }: { data: Jobs }) {
  const t = useT();
  const { act } = useAct();
  if (!data.jobs.length) {
    return (
      <Section title={t("Job history")}>
        <Empty>{t("No jobs yet. Find videos or generate a video, and every run shows up here.")}</Empty>
      </Section>
    );
  }
  const clear = data.jobs.some((j) => j.state !== "running") && (
    <ConfirmButton icon="delete" small label={t("Clear finished")} onConfirm={() => act("DELETE", "jobs")} />
  );
  return (
    <div className="cr-split">
      <div className="cr-side">
        <Muted>{t("Every Find videos and Generate run, newest first. Deleting a record also removes its log.")}</Muted>
        <div className="cr-stats">
          {data.stats.map((s) => (
            <div key={s.kind} className="cr-stat">
              <div className="cr-stat-label">{t(STATS[s.kind])}</div>
              <div className="cr-stat-value">{s.average_secs === null ? "—" : duration(s.average_secs)}</div>
              <div className="cr-stat-caption">{t("Average time")}</div>
              <div className="cr-stat-note">
                {joined([
                  s.runs === 1 ? t("{count} run", { count: 1 }) : t("{count} runs", { count: s.runs }),
                  s.successful === 0
                    ? t("No successful runs yet")
                    : s.successful === 1
                      ? t("{count} successful run", { count: 1 })
                      : t("{count} successful runs", { count: s.successful }),
                  s.cost_usd > 0 && t("{cost} total", { cost: cost(s.cost_usd) }),
                ])}
              </div>
            </div>
          ))}
        </div>
      </div>
      <div className="cr-main">
        <Section title={t("Job history")} aside={clear}>
          <ul className="cr-list">
            {data.jobs.map((j) => (
              <JobRow key={j.id} job={j} />
            ))}
          </ul>
        </Section>
      </div>
    </div>
  );
}

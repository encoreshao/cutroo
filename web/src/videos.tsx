import { useEffect, useId, useRef, useState } from "react";
import { type MissingVideo, mediaUrl, type PublishCopy, type Video, type Videos, videoPath } from "./api";
import { matches, when } from "./format";
import { useAct, useShell } from "./hooks";
import { msg, useT } from "./i18n";
import { LogButton, RunningJobs } from "./jobs";
import {
  ConfirmButton, CopyButton, Dialog, Empty, Errors, Icon, IconButton, Muted, Pill, PLATFORMS, StopButton, type Tone,
} from "./ui";

const STATUS: Record<Video["status"], [Tone, string]> = {
  rendering: ["accent", msg("Rendering")],
  published: ["ok", msg("Published")],
  partly: ["accent", msg("Partly published")],
  approved: ["ok", msg("Approved")],
  ready: ["neutral", msg("Ready for review")],
  no_file: ["warn", msg("No video file")],
};

function Status({ v }: { v: Video }) {
  const t = useT();
  const [tone, label] = STATUS[v.status];
  return <Pill tone={tone}>{t(label)}</Pill>;
}

const canShare = () => typeof navigator.share === "function";

/** Hand the text, and the video as a file where the browser can, to the system's share sheet. */
async function share(text: string, url?: string) {
  const cancelled = () => {};
  if (url) {
    try {
      const blob = await (await fetch(url, { headers: { range: "bytes=0-0" } })).blob();
      const name = decodeURIComponent(url.split("/").pop() ?? "video.mp4");
      if (navigator.canShare?.({ files: [new File([blob], name, { type: "video/mp4" })] })) {
        const file = new File([await wholeFile(url)], name, { type: "video/mp4" });
        return await navigator.share({ files: [file], text, title: text }).catch(cancelled);
      }
    } catch {
      // Fall through to sharing the text alone.
    }
  }
  await navigator.share({ text }).catch(cancelled);
}

/** The server sends at most 8 MiB per range, and refuses to send a big file whole. */
export async function wholeFile(url: string): Promise<Blob> {
  const parts: Blob[] = [];
  let [at, total] = [0, 1];
  while (at < total) {
    const res = await fetch(url, { headers: { range: `bytes=${at}-` } });
    if (res.status !== 206) throw new Error(String(res.status));
    const part = await res.blob();
    if (!part.size) throw new Error("empty part");
    total = Number(res.headers.get("content-range")?.split("/")[1]);
    if (!Number.isFinite(total)) throw new Error("no length");
    parts.push(part);
    at += part.size;
  }
  return new Blob(parts, { type: "video/mp4" });
}

function Poster({ v }: { v: Video }) {
  const t = useT();
  const { go } = useShell();
  const { act } = useAct();
  return (
    <li className={v.published ? "is-published" : undefined}>
      <button
        type="button"
        className="cr-poster"
        aria-haspopup="dialog"
        aria-label={t("Open {title}", { title: v.title })}
        onClick={() => go(`/videos/${encodeURIComponent(v.slug)}`)}
      >
        <span className="cr-poster-media">
          {v.cover ? (
            <img src={mediaUrl(v.slug, v.cover)} alt="" loading="lazy" decoding="async" />
          ) : (
            <span className="cr-poster-blank">
              <Icon name="video" />
              <small>{t("No cover")}</small>
            </span>
          )}
          {v.video && (
            <span className="cr-play">
              <svg viewBox="0 0 24 24" aria-hidden="true">
                <path d="M8 5.5v13l11-6.5z" />
              </svg>
            </span>
          )}
          {v.published && (
            <span className="cr-poster-check">
              <Icon name="check_circle" />
            </span>
          )}
          <span className="cr-poster-status">
            <Status v={v} />
            <span className="cr-poster-title">{v.title}</span>
          </span>
        </span>
      </button>
      <div className="cr-poster-tools">
        <IconButton
          icon="check_circle"
          className={v.published ? "is-on" : ""}
          pressed={v.published}
          label={v.published ? t("Mark as not published") : t("Mark as published")}
          onClick={() => act("POST", `${videoPath(v.slug)}/published`, { on: !v.published })}
        />
        {v.video && canShare() && (
          <IconButton icon="send" label={t("Share")} onClick={() => share(v.title, mediaUrl(v.slug, v.video!))} />
        )}
        {(v.video || v.cover) && (
          <IconButton icon="folder" label={t("Open folder")} onClick={() => act("POST", `${videoPath(v.slug)}/folder`)} />
        )}
      </div>
    </li>
  );
}

function Missing({ v }: { v: MissingVideo }) {
  const t = useT();
  const { act } = useAct();
  return (
    <li className={`is-missing ${v.published ? "is-published" : ""}`}>
      <div className="cr-poster-static">
        <span className="cr-poster-media">
          <span className="cr-poster-blank">
            <Icon name="video" />
            <small>{t("Files removed")}</small>
          </span>
          <span className="cr-poster-status">
            {v.published ? <Pill tone="ok">{t("Published")}</Pill> : <Pill tone="neutral">{t("Files removed")}</Pill>}
            <span className="cr-poster-title">{v.title}</span>
          </span>
        </span>
      </div>
      <div className="cr-poster-tools">
        <ConfirmButton icon="delete" small label={t("Remove record")} onConfirm={() => act("DELETE", videoPath(v.slug))} />
      </div>
    </li>
  );
}

function CopyField({ label, text, clamp }: { label: string; text: string; clamp?: boolean }) {
  const t = useT();
  const id = useId();
  const ref = useRef<HTMLParagraphElement>(null);
  const [open, setOpen] = useState(false);
  const [cut, setCut] = useState(false);
  // Show more only where the clamp really hides text, whenever the text gets another size: a
  // popup has none until it opens.
  useEffect(() => {
    const p = ref.current;
    if (!p || !clamp || open) return;
    const watch = new ResizeObserver(() => setCut(p.scrollHeight > p.clientHeight + 1));
    watch.observe(p);
    return () => watch.disconnect();
  }, [clamp, open, text]);
  if (!text.trim()) return null;
  return (
    <div className="cr-field">
      <div className="cr-field-head">
        <span className="cr-label">{label}</span>
        <CopyButton text={text} label={t("Copy")} />
      </div>
      <p ref={ref} id={id} className={`cr-field-text ${clamp && !open ? "cr-clamp" : ""}`}>
        {text}
      </p>
      {cut && (
        <button type="button" className="cr-link" aria-controls={id} aria-expanded={open} onClick={() => setOpen(!open)}>
          {open ? t("Show less") : t("Show more")}
        </button>
      )}
    </div>
  );
}

function PlatformGroup({ slug, copy, open, onToggle }: { slug: string; copy: PublishCopy; open: boolean; onToggle: () => void }) {
  const t = useT();
  const { act, busy } = useAct();
  const all = [copy.title, copy.caption, copy.hashtags]
    .map((s) => s.trim())
    .filter(Boolean)
    .join("\n\n");
  return (
    <details className="cr-group" open={open}>
      <summary
        onClick={(e) => {
          e.preventDefault();
          onToggle();
        }}
      >
        <span className="cr-group-title">{PLATFORMS[copy.platform] ?? copy.platform}</span>
        {copy.published && <Pill tone="ok">{t("Published")}</Pill>}
        <span className="cr-chevron" aria-hidden="true" />
      </summary>
      {open && (
        <div className="cr-group-body">
          {!all && <Muted>{t("This platform has no text for this video yet.")}</Muted>}
          <CopyField label={t("Title")} text={copy.title} />
          <CopyField label={t("Caption")} text={copy.caption} clamp />
          <CopyField label={t("Hashtags")} text={copy.hashtags} />
          <div className="cr-group-actions">
            {all && <CopyButton text={all} label={t("Copy all")} />}
            {all && canShare() && (
              <button type="button" className="cr-btn cr-btn-plain cr-btn-small" onClick={() => share(all)}>
                <Icon name="send" /> {t("Share")}
              </button>
            )}
            <button
              type="button"
              className="cr-btn cr-btn-plain cr-btn-small"
              disabled={busy}
              onClick={() => act("POST", `${videoPath(slug)}/published`, { platform: copy.platform, on: !copy.published })}
            >
              <Icon name="check_circle" /> {copy.published ? t("Mark as not published") : t("Mark as published")}
            </button>
          </div>
        </div>
      )}
    </details>
  );
}

function MoreMenu({ v, onDeleted }: { v: Video; onDeleted: () => void }) {
  const t = useT();
  const { act } = useAct();
  const [open, setOpen] = useState(false);
  const ref = useRef<HTMLDivElement>(null);
  useEffect(() => {
    if (!open) return;
    const outside = (e: MouseEvent) => !ref.current?.contains(e.target as Node) && setOpen(false);
    // Escape closes the menu first, and the popup only when pressed again.
    const key = (e: KeyboardEvent) => {
      if (e.key !== "Escape") return;
      e.preventDefault();
      e.stopPropagation();
      setOpen(false);
    };
    document.addEventListener("mousedown", outside);
    document.addEventListener("keydown", key, true);
    return () => {
      document.removeEventListener("mousedown", outside);
      document.removeEventListener("keydown", key, true);
    };
  }, [open]);
  return (
    <div className="cr-menu" ref={ref}>
      <button type="button" className="cr-btn cr-btn-plain" aria-expanded={open} onClick={() => setOpen(!open)}>
        <Icon name="more_horiz" /> {t("More")}
      </button>
      {open && (
        <div className="cr-menu-list">
          {(v.video || v.cover) && (
            <button type="button" className="cr-btn cr-btn-plain" onClick={() => act("POST", `${videoPath(v.slug)}/folder`)}>
              <Icon name="folder" /> {t("Open folder")}
            </button>
          )}
          {v.source_url && (
            <a className="cr-btn cr-btn-plain" href={v.source_url} target="_blank" rel="noopener noreferrer">
              <Icon name="open_in_new" /> {t("Source")}
            </a>
          )}
          {v.last_job && <LogButton jobId={v.last_job} />}
          <button
            type="button"
            className="cr-btn cr-btn-plain"
            onClick={() => act("POST", `${videoPath(v.slug)}/published`, { on: !v.published })}
          >
            <Icon name="check_circle" /> {v.published ? t("Mark as not published") : t("Mark as published")}
          </button>
          <div className="cr-menu-sep" />
          <ConfirmButton
            icon="delete"
            label={t("Delete video")}
            onConfirm={async () => {
              if (await act("DELETE", videoPath(v.slug))) onDeleted();
            }}
          />
        </div>
      )}
    </div>
  );
}

function VideoDialog({ v, onClose }: { v: Video; onClose: () => void }) {
  const t = useT();
  const { act, busy } = useAct();
  const [open, setOpen] = useState(v.copies[0]?.platform ?? "");
  return (
    <Dialog className="cr-dialog" label={v.title} onClose={onClose}>
      <div className="cr-dialog-inner">
        <header className="cr-dialog-head">
          <div className="cr-dialog-titles">
            <h2>{v.title}</h2>
            <div className="cr-badges">
              <Status v={v} />
              <span className="cr-meta">{when(v.created_at)}</span>
            </div>
          </div>
          <IconButton icon="close" label={t("Close")} onClick={onClose} />
        </header>
        <div className="cr-dialog-body">
          <div className="cr-player">
            {v.video ? (
              <video
                controls
                playsInline
                preload="metadata"
                src={mediaUrl(v.slug, v.video)}
                poster={v.cover ? mediaUrl(v.slug, v.cover) : undefined}
              />
            ) : (
              <div className="cr-player-empty">{t("No video file")}</div>
            )}
          </div>
          <div className="cr-details">
            <div className="cr-toolbar">
              <div className="cr-actions">
                {(v.approved || (!v.running_job && v.video)) && (
                  <button
                    type="button"
                    className={`cr-btn ${v.approved ? "cr-btn-plain" : "cr-btn-primary"}`}
                    disabled={busy}
                    onClick={() => act("POST", `${videoPath(v.slug)}/approve`, { on: !v.approved })}
                  >
                    <Icon name={v.approved ? "close" : "check_circle"} /> {v.approved ? t("Remove approval") : t("Approve")}
                  </button>
                )}
                {v.video && canShare() && (
                  <button type="button" className="cr-btn cr-btn-plain" onClick={() => share(v.title, mediaUrl(v.slug, v.video!))}>
                    <Icon name="send" /> {t("Share")}
                  </button>
                )}
                {v.running_job && <StopButton jobId={v.running_job} />}
              </div>
              <MoreMenu v={v} onDeleted={onClose} />
            </div>
            <div className="cr-publish">
              <div className="cr-label">{t("Publish")}</div>
              {v.copies.map((c) => (
                <PlatformGroup
                  key={c.platform}
                  slug={v.slug}
                  copy={c}
                  open={open === c.platform}
                  onToggle={() => setOpen(open === c.platform ? "" : c.platform)}
                />
              ))}
              {!v.copies.length && (
                <Muted>
                  {t("No publish text yet. When a title, caption and hashtags are written for this video, they show up here.")}
                </Muted>
              )}
            </div>
          </div>
        </div>
      </div>
    </Dialog>
  );
}

export function VideosTab({ data, slug }: { data: Videos; slug: string | null }) {
  const t = useT();
  const { go } = useShell();
  const [query, setQuery] = useState("");
  const videos = data.videos.filter((v) => matches(query, v.title, v.source_url));
  const missing = data.missing.filter((v) => matches(query, v.title, v.source_url));
  const current = data.videos.find((v) => v.slug === slug);
  const search = (
    <label className="cr-search-field cr-video-search">
      <Icon name="search" />
      <input
        type="search"
        autoComplete="off"
        spellCheck={false}
        value={query}
        onChange={(e) => setQuery(e.target.value)}
        placeholder={t("Search by name or link")}
        aria-label={t("Search videos by name or source link")}
      />
    </label>
  );
  const any = data.videos.length + data.missing.length > 0;
  return (
    <>
      <RunningJobs title={t("Generating")} jobs={data.running} />
      <Errors errors={data.errors} />
      <section className="cr-section" aria-label={t("Videos")}>
        {any && search}
        {!any && (
          <Empty>
            {t("No videos yet. Generate one from a source under Discover; finished videos in {path} show up here.", { path: data.root })}
          </Empty>
        )}
        {any && !videos.length && !missing.length && <Muted>{t("No videos match your search.")}</Muted>}
        <ul className="cr-grid">
          {videos.map((v) => (
            <Poster key={v.slug} v={v} />
          ))}
          {missing.map((v) => (
            <Missing key={v.slug} v={v} />
          ))}
        </ul>
      </section>
      {current && <VideoDialog key={current.slug} v={current} onClose={() => go("/videos")} />}
    </>
  );
}

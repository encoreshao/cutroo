import { type ComponentType, useCallback, useEffect, useMemo, useRef, useState } from "react";
import type { Job, Message } from "./api";
import { DiscoverTab } from "./discover";
import { ShellContext, useData } from "./hooks";
import { initialLang, type Lang, LangContext, msg, saveLang, useMessage, useT } from "./i18n";
import type { IconName } from "./icons";
import { JobsTab, NowCutting } from "./jobs";
import { LibraryTab } from "./library";
import { LogSheet } from "./log";
import { SettingsSheet } from "./settings";
import { ShowcaseTab } from "./showcase";
import { Go, Icon, IconButton, Muted } from "./ui";
import { VideosTab } from "./videos";

const TABS = {
  discover: msg("Discover"),
  library: msg("Library"),
  showcase: msg("Showcase"),
  videos: msg("Videos"),
  jobs: msg("Jobs"),
};
type Tab = keyof typeof TABS;
const TAB_ICONS: Record<Tab, IconName> = {
  discover: "compass",
  library: "library",
  showcase: "monitor_play",
  videos: "film",
  jobs: "activity",
};

/** `/videos/<slug>` opens that video; an unknown address is Discover. */
export function parsePath(path: string): { tab: Tab; slug: string | null } {
  const [, tab = "", slug = ""] = path.split("/");
  if (!Object.hasOwn(TABS, tab)) return { tab: "discover", slug: null };
  let name: string | null = null;
  try {
    name = (tab === "videos" && decodeURIComponent(slug)) || null;
  } catch {
    // A badly encoded address opens the list.
  }
  return { tab: tab as Tab, slug: name };
}

const hasRunning = (d: unknown): boolean => {
  const { running, jobs, entries } = d as { running?: Job[]; jobs?: Job[]; entries?: { running_job: string | null }[] };
  return !!running?.length || !!jobs?.some((j) => j.state === "running") || !!entries?.some((e) => e.running_job);
};

/** One tab: loads its data and hands it to `View`. */
function Load<T>({ path, View, slug }: { path: string; View: ComponentType<{ data: T; slug: string | null }>; slug: string | null }) {
  const t = useT();
  const message = useMessage();
  const { data, error } = useData<T>(path, hasRunning);
  return (
    <>
      {error && (
        <p className="notice" role="alert">
          {message(error)}
        </p>
      )}
      {data ? <View data={data} slug={slug} /> : !error && <Muted>{t("Loading…")}</Muted>}
    </>
  );
}

function Toast({ m, ok, onClose }: { m: Message; ok: boolean; onClose: () => void }) {
  const t = useT();
  const message = useMessage();
  const ref = useRef<HTMLDivElement>(null);
  // As a popover it is drawn above an open popup too.
  useEffect(() => ref.current?.showPopover?.(), []);
  useEffect(() => {
    if (!ok) return;
    const timer = setTimeout(onClose, 6000);
    return () => clearTimeout(timer);
  }, [m, ok, onClose]);
  return (
    <div ref={ref} popover="manual" className={`toast ${ok ? "is-ok" : "is-error"}`} role={ok ? "status" : "alert"}>
      {message(m)}
      <IconButton icon="close" label={t("Close")} onClick={onClose} />
    </div>
  );
}

function Page({ tab, slug, onSettings }: { tab: Tab; slug: string | null; onSettings: () => void }) {
  const t = useT();
  useEffect(() => {
    document.title = `${t(TABS[tab])} · Cutroo`;
  });
  return (
    <div className="cr-app">
      <div className="cr-sidebar">
        <div className="cr-brand">
          <img src="/favicon.svg" alt="" /> Cutroo
        </div>
        <nav className="cr-nav" aria-label={t("Page sections")}>
          {Object.entries(TABS).map(([key, label]) => (
            <Go key={key} to={`/${key}`} className="cr-navitem" current={key === tab}>
              <span className={`cr-navicon is-${key}`}>
                <Icon name={TAB_ICONS[key as Tab]} />
              </span>
              <span className="cr-navlabel">{t(label)}</span>
            </Go>
          ))}
        </nav>
        <NowCutting />
        <button type="button" className="cr-navitem cr-settings" onClick={onSettings}>
          <span className="cr-navicon">
            <Icon name="tune" />
          </span>
          <span className="cr-navlabel">{t("Settings")}</span>
        </button>
      </div>
      <main className="cr">
        <h1>{t(TABS[tab])}</h1>
        {tab === "discover" && <Load path="discover" View={DiscoverTab} slug={slug} />}
        {tab === "library" && <Load path="library" View={LibraryTab} slug={slug} />}
        {tab === "showcase" && <Load path="showcase" View={ShowcaseTab} slug={slug} />}
        {tab === "videos" && <Load path="videos" View={VideosTab} slug={slug} />}
        {tab === "jobs" && <Load path="jobs" View={JobsTab} slug={slug} />}
      </main>
    </div>
  );
}

export function App() {
  const [path, setPath] = useState(location.pathname);
  const [lang, setLang] = useState<Lang>(initialLang);
  const [toast, setToast] = useState<{ m: Message; ok: boolean; id: number } | null>(null);
  const [log, setLog] = useState<string | null>(null);
  const [settings, setSettings] = useState(false);
  const closeToast = useCallback(() => setToast(null), []);

  useEffect(() => {
    const back = () => setPath(location.pathname);
    window.addEventListener("popstate", back);
    return () => window.removeEventListener("popstate", back);
  }, []);
  useEffect(() => {
    document.documentElement.lang = lang;
  }, [lang]);

  const shell = useMemo(
    () => ({
      say: (m: Message, ok: boolean) => setToast({ m, ok, id: Date.now() }),
      openLog: setLog,
      openSettings: () => setSettings(true),
      go: (to: string) => {
        history.pushState(null, "", to);
        setPath(to);
      },
    }),
    [],
  );
  return (
    <LangContext value={lang}>
      <ShellContext value={shell}>
        <Page {...parsePath(path)} onSettings={shell.openSettings} />
        {settings && (
          <SettingsSheet
            lang={lang}
            onLang={(l) => {
              saveLang(l);
              setLang(l);
            }}
            onClose={() => setSettings(false)}
          />
        )}
        {log && <LogSheet key={log} jobId={log} onClose={() => setLog(null)} />}
        {toast && <Toast key={toast.id} m={toast.m} ok={toast.ok} onClose={closeToast} />}
      </ShellContext>
    </LangContext>
  );
}

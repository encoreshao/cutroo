import { type ReactNode, useEffect, useRef, useState } from "react";
import { useAct, useShell } from "./hooks";
import { ICONS, type IconName } from "./icons";
import { msg, useT } from "./i18n";

export const PLATFORMS: Record<string, string> = {
  wechat: "WeChat",
  douyin: "Douyin",
  linkedin: "LinkedIn",
  facebook: "Facebook",
};
export const DEFAULT_PLATFORMS = ["wechat", "douyin"];

export function Icon({ name }: { name: IconName }) {
  return <svg className="icon" viewBox="0 0 24 24" aria-hidden="true" dangerouslySetInnerHTML={{ __html: ICONS[name] }} />;
}

export type Tone = "neutral" | "accent" | "ok" | "warn" | "error";
export const Pill = ({ tone, children }: { tone: Tone; children: ReactNode }) => (
  <span className={`cr-pill cr-pill-${tone}`}>{children}</span>
);

export const Muted = ({ children }: { children: ReactNode }) => <p className="cr-muted">{children}</p>;
export const Empty = ({ children }: { children: ReactNode }) => (
  <div className="cr-surface cr-empty">
    <Muted>{children}</Muted>
  </div>
);

export function Section({ title, aside, children }: { title: string; aside?: ReactNode; children: ReactNode }) {
  return (
    <section className="cr-section">
      <div className="cr-section-head">
        <h2>{title}</h2>
        {aside}
      </div>
      {children}
    </section>
  );
}

export function Errors({ errors }: { errors: string[] }) {
  const t = useT();
  if (!errors.length) return null;
  return (
    <Section title={t("Some files could not be read")}>
      {errors.map((e) => (
        <p key={e} className="notice">
          {e}
        </p>
      ))}
    </Section>
  );
}

/** A modal popup or side sheet: Escape, the backdrop and its own buttons close it, and the
 *  focus goes back to where it was. */
export function Dialog(props: { className: string; label: string; onClose: () => void; children: ReactNode }) {
  const ref = useRef<HTMLDialogElement>(null);
  useEffect(() => {
    const before = document.activeElement;
    const d = ref.current;
    if (d && !d.open) d.showModal();
    return () => {
      if (before instanceof HTMLElement && before.isConnected) before.focus();
    };
  }, []);
  return (
    <dialog
      ref={ref}
      className={props.className}
      aria-label={props.label}
      onClose={(e) => e.target === ref.current && props.onClose()}
      onMouseDown={(e) => e.target === ref.current && props.onClose()}
    >
      {props.children}
    </dialog>
  );
}

export function IconButton(props: { icon: IconName; label: string; onClick: () => void; className?: string; pressed?: boolean }) {
  return (
    <button
      type="button"
      className={`cr-icon-btn ${props.className ?? ""}`}
      aria-label={props.label}
      title={props.label}
      aria-pressed={props.pressed}
      onClick={props.onClick}
    >
      <Icon name={props.icon} />
    </button>
  );
}

const ARMED_MS = 4000;
/** Two clicks of one double-click never count as "again". */
const DOUBLE_CLICK_MS = 500;

/** A button that asks for a second click before it deletes. */
export function ConfirmButton(props: { icon: IconName; label: string; small?: boolean; onConfirm: () => void }) {
  const t = useT();
  const [armedAt, setArmedAt] = useState(0);
  useEffect(() => {
    if (!armedAt) return;
    const timer = setTimeout(() => setArmedAt(0), ARMED_MS);
    return () => clearTimeout(timer);
  }, [armedAt]);
  const click = () => {
    if (!armedAt) setArmedAt(Date.now());
    else if (Date.now() - armedAt > DOUBLE_CLICK_MS) {
      setArmedAt(0);
      props.onConfirm();
    }
  };
  return (
    <button type="button" className={`cr-btn cr-btn-plain ${props.small ? "cr-btn-small" : ""} ${armedAt ? "is-armed" : ""}`} onClick={click}>
      {armedAt ? (
        t("Click again to confirm")
      ) : (
        <>
          <Icon name={props.icon} /> {props.label}
        </>
      )}
    </button>
  );
}

async function copyText(text: string): Promise<boolean> {
  try {
    await navigator.clipboard.writeText(text);
    return true;
  } catch {
    return false;
  }
}

/** Whether the last copy was a moment ago, and the function that copies. */
export function useCopy() {
  const { say } = useShell();
  const [copied, setCopied] = useState(false);
  useEffect(() => {
    if (!copied) return;
    const timer = setTimeout(() => setCopied(false), 1600);
    return () => clearTimeout(timer);
  }, [copied]);
  const copy = async (text: string) => {
    if (await copyText(text)) setCopied(true);
    else say({ message: msg("Could not copy the text"), params: {} }, false);
  };
  return { copied, copy };
}

export function CopyButton({ text, label }: { text: string; label: string }) {
  const t = useT();
  const { copied, copy } = useCopy();
  return (
    <button type="button" className="cr-btn cr-btn-plain cr-btn-small" onClick={() => copy(text)}>
      <Icon name="content_copy" /> {copied ? t("Copied") : label}
    </button>
  );
}

export function RightsCheck({ label, on, onChange }: { label: string; on: boolean; onChange: (on: boolean) => void }) {
  return (
    <label className="cr-check">
      <input type="checkbox" checked={on} onChange={(e) => onChange(e.target.checked)} />
      <span className="cr-check-box" aria-hidden="true" />
      <span className="cr-check-label">{label}</span>
    </label>
  );
}

export function PlatformPicker({ picked, onChange }: { picked: string[]; onChange: (p: string[]) => void }) {
  const t = useT();
  return (
    <div className="cr-field">
      <span className="cr-label">{t("Publish to")}</span>
      <div className="cr-platforms" role="group" aria-label={t("Platforms")}>
        {Object.entries(PLATFORMS).map(([key, label]) => (
          <label key={key} className="cr-chip">
            <input
              type="checkbox"
              checked={picked.includes(key)}
              onChange={(e) => onChange(e.target.checked ? [...picked, key] : picked.filter((p) => p !== key))}
            />
            <span>{label}</span>
          </label>
        ))}
      </div>
      <Muted>
        {t("Publish text is written for the platforms you tick. LinkedIn and Facebook also get a 4:5 video and English text.")}
      </Muted>
    </div>
  );
}

/** A link that changes the tab without loading the page again. */
export function Go(props: { to: string; className?: string; current?: boolean; children: ReactNode }) {
  const { go } = useShell();
  return (
    <a
      href={props.to}
      className={props.className}
      aria-current={props.current ? "page" : undefined}
      onClick={(e) => {
        if (e.metaKey || e.ctrlKey || e.shiftKey) return;
        e.preventDefault();
        go(props.to);
      }}
    >
      {props.children}
    </a>
  );
}

export function StopButton({ jobId }: { jobId: string }) {
  const t = useT();
  const { act, busy } = useAct();
  return (
    <button type="button" className="cr-btn cr-btn-plain" disabled={busy} onClick={() => act("POST", `jobs/${jobId}/stop`)}>
      <Icon name="stop" /> {t("Stop")}
    </button>
  );
}

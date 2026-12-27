import { type ReactNode, useState } from "react";
import type { Settings } from "./api";
import { useAct, useData } from "./hooks";
import { type Lang, LANGS, useMessage, useT } from "./i18n";
import { LAYOUTS } from "./layouts";
import { savedTheme, saveTheme, THEMES, type Theme } from "./theme";
import { Dialog, Icon, IconButton, Muted, Pill } from "./ui";

const CLI_NAMES: Record<string, string> = { claude: "Claude Code", codex: "Codex", cursor: "Cursor" };

const Field = ({ label, htmlFor, row, children }: { label: string; htmlFor?: string; row?: boolean; children: ReactNode }) => (
  <div className={`cr-field ${row ? "is-row" : ""}`}>
    {htmlFor ? (
      <label className="cr-label" htmlFor={htmlFor}>
        {label}
      </label>
    ) : (
      <span className="cr-label">{label}</span>
    )}
    {children}
  </div>
);

interface Props {
  lang: Lang;
  onLang: (lang: Lang) => void;
  onClose: () => void;
}

export function SettingsSheet(props: Props) {
  const t = useT();
  const message = useMessage();
  const { data, error } = useData<Settings>("settings", () => false);
  return (
    <Dialog className="cr-sheet" label={t("Settings")} onClose={props.onClose}>
      <div className="cr-sheet-inner">
        <header className="cr-sheet-head">
          <h2>{t("Settings")}</h2>
          <IconButton icon="close" label={t("Close")} onClick={props.onClose} />
        </header>
        {error && !data && (
          <div className="cr-settings-body">
            <p className="notice">{message(error)}</p>
          </div>
        )}
        {data && <Form {...props} data={data} />}
      </div>
    </Dialog>
  );
}

function InstallSkills({ installers }: { installers: string[] }) {
  const t = useT();
  const { act, busy } = useAct();
  if (!installers.length) return <Muted>{t("Install Claude Code or Codex first, then open Settings again.")}</Muted>;
  return (
    <>
      <div className="cr-actions">
        {installers.map((cli) => (
          <button
            key={cli}
            type="button"
            className="cr-btn cr-btn-soft"
            disabled={busy}
            onClick={() => act("POST", "skills/install", { cli })}
          >
            {t("Install in {name}", { name: CLI_NAMES[cli] ?? cli })}
          </button>
        ))}
      </div>
      <Muted>
        <span role="status">
          {busy ? t("Installing the skills. This can take a minute.") : t("Either one is enough: every AI tool can use them.")}
        </span>
      </Muted>
    </>
  );
}

/** One form, one Save. The fields start from what was saved when the sheet opened. */
function Form({ data, lang, onLang, onClose }: Props & { data: Settings }) {
  const t = useT();
  const { act, busy } = useAct();
  const [layout, setLayout] = useState(data.layout);
  const [cli, setCli] = useState(data.cli);
  const [hook, setHook] = useState("");
  const [slackOff, setSlackOff] = useState(false);
  const [newLang, setNewLang] = useState(lang);
  const [theme, setTheme] = useState(savedTheme);
  const save = async () => {
    const slack = hook.trim() ? { slack_webhook: hook } : slackOff ? { slack_webhook: "" } : {};
    // An older skill has one layout: do not replace the choice made for a newer one.
    const pick = data.layouts_supported ? { layout } : {};
    if (await act("POST", "settings", { cli, ...pick, ...slack })) {
      onLang(newLang);
      saveTheme(theme);
      onClose();
    }
  };
  return (
    <form
      className="cr-settings-form"
      onSubmit={(e) => {
        e.preventDefault();
        save();
      }}
    >
      <div className="cr-settings-body set-stack">
        <Field label={t("Video layout")}>
          <Muted>
            {t("The frame every new generated video is rendered in, with a matching cover. Showcase videos use their promo template instead.")}
          </Muted>
          {!data.layouts_supported && (
            <p className="cr-settings-note">
              <Icon name="warning" />{" "}
              {t("The installed inspire-video skill has only the Classic layout. Update it to pick another.")}
            </p>
          )}
          <div className="cr-layouts" role="radiogroup" aria-label={t("Video layout")}>
            {data.layouts.map((id) => {
              const l = LAYOUTS[id];
              const off = !data.layouts_supported && id !== "classic";
              return (
                l && (
                  <label key={id} className={`cr-layout ${off ? "is-off" : ""}`}>
                    <input type="radio" name="layout" checked={layout === id} disabled={off} onChange={() => setLayout(id)} />
                    <svg className="cr-layout-sketch" viewBox="0 0 36 64" aria-hidden="true" dangerouslySetInnerHTML={{ __html: l.sketch }} />
                    <span className="cr-layout-text">
                      <span className="cr-layout-name">{t(l.name)}</span>
                      <span className="cr-layout-desc">{t(l.description)}</span>
                    </span>
                  </label>
                )
              );
            })}
          </div>
        </Field>
        <Field label={t("AI tool")} htmlFor="set-cli" row>
          <select id="set-cli" className="cr-select" value={cli} onChange={(e) => setCli(e.target.value)}>
            {data.clis.map((c) => (
              <option key={c} value={c}>
                {CLI_NAMES[c] ?? c}
              </option>
            ))}
          </select>
          {cli === "cursor" && (
            <p className="cr-settings-note">
              <Icon name="warning" />{" "}
              {t("Cursor makes videos only, and nothing limits what it may read, run or spend. Finding videos needs Claude Code or Codex.")}
            </p>
          )}
        </Field>
        <Field label={t("Slack webhook")} htmlFor="set-slack">
          <input
            id="set-slack"
            className="set-input"
            type="password"
            autoComplete="off"
            value={hook}
            disabled={slackOff}
            onChange={(e) => setHook(e.target.value)}
            placeholder={data.slack ? t("Saved. Paste a new address to replace it") : "https://hooks.slack.com/services/…"}
          />
          <Muted>{t("Sends one message when a job finishes. The address is kept on this Mac only.")}</Muted>
          {data.slack && (
            <label className="cr-switch cr-switch-row">
              <span>{t("Turn Slack messages off")}</span>
              <input type="checkbox" checked={slackOff} onChange={(e) => setSlackOff(e.target.checked)} />
              <span className="cr-switch-track" aria-hidden="true" />
            </label>
          )}
        </Field>
        <Field label={t("Appearance")} htmlFor="set-theme" row>
          <select id="set-theme" className="cr-select" value={theme} onChange={(e) => setTheme(e.target.value as Theme)}>
            {Object.entries(THEMES).map(([key, name]) => (
              <option key={key} value={key}>
                {t(name)}
              </option>
            ))}
          </select>
        </Field>
        <Field label={t("Language")} htmlFor="set-lang" row>
          <select id="set-lang" className="cr-select" value={newLang} onChange={(e) => setNewLang(e.target.value as Lang)}>
            {Object.entries(LANGS).map(([key, name]) => (
              <option key={key} value={key}>
                {name}
              </option>
            ))}
          </select>
        </Field>
        <Field label={t("Skills")}>
          <ul className="set-skills">
            {data.skills.map((s) => (
              <li key={s.name}>
                {s.name}
                {s.installed ? <Pill tone="ok">{t("Installed")}</Pill> : <Pill tone="warn">{t("Not installed")}</Pill>}
              </li>
            ))}
          </ul>
          {data.skills.some((s) => !s.installed) && <InstallSkills installers={data.installers} />}
        </Field>
      </div>
      <footer className="cr-settings-foot">
        <button type="button" className="cr-btn cr-btn-plain" onClick={onClose}>
          {t("Cancel")}
        </button>
        <button type="submit" className="cr-btn cr-btn-primary" disabled={busy}>
          {t("Save")}
        </button>
      </footer>
    </form>
  );
}

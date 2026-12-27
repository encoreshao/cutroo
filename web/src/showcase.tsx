import { useContext, useState } from "react";
import { ApiError, type Showcase, send, type Template, templateUrl } from "./api";
import { useAct, useShell } from "./hooks";
import { LangContext, msg, useT } from "./i18n";
import { RunningJobs } from "./jobs";
import { DEFAULT_PLATFORMS, Dialog, Icon, IconButton, Muted, PlatformPicker, RightsCheck, Section } from "./ui";

/** The texts of the templates the skill ships, translated only while the skill still says the
 *  same; a new or reworded template shows the skill's own text. */
const KNOWN = new Set([
  msg("Cinematic tour"),
  msg("Slow pushes and spotlights over the real page; calm and premium. The default."),
  msg("Calm explainer"),
  msg("Gentle spotlights and long pans that let each section be read; for explainers and docs."),
  msg("Minimal"),
  msg("Only the two simplest camera moves and one statement; the safest choice for any page."),
  msg("Punchy launch"),
  msg("Fast cuts with a punch-in and bold statements; for launches and short attention spans."),
  msg("Guided tour"),
  msg("A cursor points at each feature and clicks, with fast scrolls that brake onto the next one; for product walkthroughs."),
]);

function useTemplateText() {
  const t = useT();
  const lang = useContext(LangContext);
  return (tpl: Template) => ({
    name: KNOWN.has(tpl.name) ? t(tpl.name) : (lang === "zh" && tpl.name_zh) || tpl.name,
    description: KNOWN.has(tpl.description) ? t(tpl.description) : tpl.description,
  });
}

function Templates(props: { list: Template[]; picked: string; onPick: (id: string) => void }) {
  const t = useT();
  const text = useTemplateText();
  const [sample, setSample] = useState<Template | null>(null);
  return (
    <div className="cr-field cr-tpl-field">
      <span className="cr-label">{t("Promo template")}</span>
      <div className="cr-templates" role="radiogroup" aria-label={t("Promo template")}>
        {props.list.map((tpl) => (
          <div key={tpl.id} className="cr-tpl">
            <label className="cr-tpl-pick">
              <input type="radio" name="template" checked={props.picked === tpl.id} onChange={() => props.onPick(tpl.id)} />
              {tpl.cover ? (
                <img className="cr-tpl-cover" src={templateUrl(tpl.id, "cover")} alt="" loading="lazy" />
              ) : (
                <span className="cr-tpl-cover" aria-hidden="true" />
              )}
              <span className="cr-tpl-name">{text(tpl).name}</span>
              <span className="cr-tpl-desc">{text(tpl).description}</span>
            </label>
            {tpl.preview && (
              <button type="button" className="cr-tpl-sample" onClick={() => setSample(tpl)}>
                <Icon name="video" /> {t("Play sample")}
              </button>
            )}
          </div>
        ))}
      </div>
      <Muted>
        {t("How the camera moves and how fast the video cuts, for a website promo. A repository or screenshots use the framed walkthrough instead.")}
      </Muted>
      {sample && (
        <Dialog className="cr-dialog cr-tpl-dialog" label={text(sample).name} onClose={() => setSample(null)}>
          <div className="cr-dialog-inner">
            <header className="cr-dialog-head">
              <div className="cr-dialog-titles">
                <h2>{text(sample).name}</h2>
                <span className="cr-meta">{t("Sample clip of this template")}</span>
              </div>
              <IconButton icon="close" label={t("Close")} onClick={() => setSample(null)} />
            </header>
            <div className="cr-tpl-stage">
              <video controls playsInline autoPlay src={templateUrl(sample.id, "preview")} />
            </div>
          </div>
        </Dialog>
      )}
    </div>
  );
}

export function ShowcaseTab({ data }: { data: Showcase }) {
  const t = useT();
  const { go, say } = useShell();
  const { act, busy } = useAct();
  const [url, setUrl] = useState("");
  const [folder, setFolder] = useState("");
  const [platforms, setPlatforms] = useState(DEFAULT_PLATFORMS);
  const [voice, setVoice] = useState("none");
  const [picked, setPicked] = useState<string | null>(null);
  const [rights, setRights] = useState(false);
  const template = picked ?? data.default_template ?? "";

  const browse = async () => {
    try {
      const { path } = await send<{ path: string | null }>("POST", "pick-folder");
      if (path) setFolder(path);
    } catch (e) {
      if (e instanceof ApiError) say(e.info, false);
    }
  };
  const submit = async () => {
    if (await act("POST", "showcase", { url, folder, platforms, voice, template, rights })) go("/videos");
  };
  return (
    <>
      <Section title={t("Make a showcase video")}>
        <div className="cr-surface">
          <Muted>
            {t("Turns a website or a GitHub or GitLab repository, your own screenshots, or both into a short bilingual promo: a camera flying over the real page, or a framed walkthrough. It uses the project's own text and images only.")}
          </Muted>
          <form
            className="cr-showcase-form"
            onSubmit={(e) => {
              e.preventDefault();
              submit();
            }}
          >
            <div className="cr-field">
              <label className="cr-label" htmlFor="showcase-url">
                {t("Website or repository link")}
              </label>
              <div className="cr-field-row">
                <div className="cr-search-field">
                  <Icon name="link" />
                  <input
                    id="showcase-url"
                    inputMode="url"
                    autoComplete="off"
                    spellCheck={false}
                    value={url}
                    onChange={(e) => setUrl(e.target.value)}
                    placeholder={t("https://example.com (optional)")}
                  />
                </div>
              </div>
            </div>
            <div className="cr-field">
              <label className="cr-label" htmlFor="showcase-folder">
                {t("Screenshots folder")}
              </label>
              <div className="cr-field-row">
                <div className="cr-search-field">
                  <Icon name="folder" />
                  <input
                    id="showcase-folder"
                    autoComplete="off"
                    spellCheck={false}
                    value={folder}
                    onChange={(e) => setFolder(e.target.value)}
                    placeholder={t("A folder with a few images (optional)")}
                  />
                </div>
                <button type="button" className="cr-btn cr-btn-plain" onClick={browse}>
                  <Icon name="folder" /> {t("Browse")}
                </button>
              </div>
              <Muted>
                {t("Give a link, a folder or both. The images are copied for the job; PNG, JPG and WebP, up to 20 images.")}
              </Muted>
            </div>
            {data.templates.length > 0 && <Templates list={data.templates} picked={template} onPick={setPicked} />}
            <PlatformPicker picked={platforms} onChange={setPlatforms} />
            <div className="cr-field">
              <label className="cr-label" htmlFor="showcase-voice">
                {t("Voice")}
              </label>
              <div className="cr-field-row">
                <select id="showcase-voice" className="cr-select" value={voice} onChange={(e) => setVoice(e.target.value)}>
                  <option value="none">{t("No narration")}</option>
                  <option value="say:en">{t("Quick voice (macOS), English")}</option>
                  <option value="say:zh">{t("Quick voice (macOS), Chinese")}</option>
                  {data.voices.map((v) => (
                    <option key={v.name} value={`voice:${v.name}`}>
                      {t("{name} (your cloned voice, {language})", {
                        name: v.name,
                        language: v.language === "zh" ? t("Chinese") : t("English"),
                      })}
                    </option>
                  ))}
                </select>
              </div>
              <Muted>
                {t("Narrated videos use a synthetic voice, and the publish text says so.")}{" "}
                {!data.cloned_voices_ready &&
                  t("Cloned voices need CosyVoice 3. Set it up once with bash {script}.", { script: data.voice_setup_script })}
              </Muted>
            </div>
            <div className="cr-item-actions cr-link-actions">
              <RightsCheck
                label={t("I own this project or have permission to make a video about it")}
                on={rights}
                onChange={setRights}
              />
              <button type="submit" className="cr-btn cr-btn-primary" disabled={!rights || busy}>
                <Icon name="video" /> {t("Make showcase")}
              </button>
            </div>
          </form>
        </div>
      </Section>
      <RunningJobs title={t("Running jobs")} jobs={data.running} />
    </>
  );
}

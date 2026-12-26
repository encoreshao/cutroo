import { useLayoutEffect, useRef } from "react";
import Markdown from "react-markdown";
import { jobPath, type Log } from "./api";
import { useData } from "./hooks";
import { useMessage, useT } from "./i18n";
import { Dialog, IconButton, useCopy } from "./ui";

/** A job's log in a side sheet, following it to the end while the job runs. */
export function LogSheet({ jobId, onClose }: { jobId: string; onClose: () => void }) {
  const t = useT();
  const message = useMessage();
  const { data, error } = useData<Log>(`${jobPath(jobId)}/log`, (l) => l.running);
  const { copied, copy } = useCopy();
  const box = useRef<HTMLDivElement>(null);
  const atEnd = useRef(true);
  useLayoutEffect(() => {
    if (box.current && atEnd.current) box.current.scrollTop = box.current.scrollHeight;
  }, [data]);
  return (
    <Dialog className="cr-sheet" label={t("Job log")} onClose={onClose}>
      <div className="cr-sheet-inner">
        <header className="cr-sheet-head">
          <h2>{t("Job log")}</h2>
          <div className="cr-sheet-tools">
            <IconButton
              icon="content_copy"
              label={copied ? t("Copied") : t("Copy")}
              className={copied ? "is-copied" : ""}
              onClick={() => data?.text && copy(data.text)}
            />
            <IconButton icon="close" label={t("Close")} onClick={onClose} />
          </div>
        </header>
        <div
          className="cr-sheet-log"
          ref={box}
          tabIndex={0}
          onScroll={(e) => {
            const b = e.currentTarget;
            atEnd.current = b.scrollHeight - b.scrollTop - b.clientHeight < 24;
          }}
        >
          {error && <p className="notice">{message(error)}</p>}
          {!data && !error && t("Loading…")}
          {data && !data.blocks.length && t("Waiting for the first step…")}
          {data?.blocks.map((b, i) =>
            b.kind === "lines" ? (
              <pre key={i} className="cr-log-lines">
                {b.text}
              </pre>
            ) : (
              <div key={i} className="cr-log-md">
                <div className="cr-log-label">{b.kind === "result" ? t("Result") : t("Agent")}</div>
                <Markdown
                  disallowedElements={["img"]}
                  components={{ a: (p) => <a href={p.href} target="_blank" rel="noopener noreferrer">{p.children}</a> }}
                >
                  {b.text}
                </Markdown>
              </div>
            ),
          )}
        </div>
      </div>
    </Dialog>
  );
}

import { createContext, useCallback, useContext, useEffect, useRef, useState } from "react";
import { ApiError, get, type Message, send } from "./api";

const POLL_MS = 2000;
const listeners = new Set<() => void>();
/** Have every view on screen fetch again. */
export const refreshAll = () => listeners.forEach((f) => f());

/** What `path` answers, fetched again after every action, when the page is shown again, and
 *  every two seconds while `live` says so or the server cannot be reached. The last good
 *  answer stays on screen meanwhile. */
export function useData<T>(path: string, live: (data: T) => boolean) {
  const [data, setData] = useState<T | null>(null);
  const [error, setError] = useState<Message | null>(null);
  const isLive = useRef(live);
  isLive.current = live;

  useEffect(() => {
    let timer = 0;
    let current: AbortController | null = null;
    const load = async () => {
      clearTimeout(timer);
      current?.abort();
      const mine = (current = new AbortController());
      let again = false;
      try {
        const next = await get<T>(path, mine.signal);
        if (mine.signal.aborted) return;
        setData(next);
        setError(null);
        again = isLive.current(next);
      } catch (e) {
        if (mine.signal.aborted) return;
        setError(e instanceof ApiError ? e.info : { message: "Something went wrong", params: {} });
        again = true;
      }
      if (again && !document.hidden) timer = window.setTimeout(load, POLL_MS);
    };
    const shown = () => !document.hidden && load();
    listeners.add(load);
    document.addEventListener("visibilitychange", shown);
    window.addEventListener("focus", shown);
    load();
    return () => {
      clearTimeout(timer);
      current?.abort();
      listeners.delete(load);
      document.removeEventListener("visibilitychange", shown);
      window.removeEventListener("focus", shown);
    };
  }, [path]);
  return { data, error };
}

export interface Shell {
  /** Tell the user something at the bottom of the page. */
  say: (m: Message, ok: boolean) => void;
  openLog: (jobId: string) => void;
  openSettings: () => void;
  go: (path: string) => void;
}
export const ShellContext = createContext<Shell>({
  say: () => {},
  openLog: () => {},
  openSettings: () => {},
  go: () => {},
});
export const useShell = () => useContext(ShellContext);

/** Send a change, say how it went and refresh; resolves to whether it worked. `busy` is true
 *  until then, so a button cannot start the same thing twice. */
export function useAct() {
  const { say } = useShell();
  const [busy, setBusy] = useState(false);
  const going = useRef(false);
  const act = useCallback(
    async (method: "POST" | "DELETE", path: string, body?: unknown): Promise<boolean> => {
      if (going.current) return false;
      going.current = true;
      setBusy(true);
      try {
        say(await send(method, path, body), true);
        return true;
      } catch (e) {
        say(e instanceof ApiError ? e.info : { message: "Something went wrong", params: {} }, false);
        return false;
      } finally {
        going.current = false;
        setBusy(false);
        refreshAll();
      }
    },
    [say],
  );
  return { act, busy };
}

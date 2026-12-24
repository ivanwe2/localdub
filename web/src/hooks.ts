// The page's live data and small pieces of state, as React hooks (C#: services the components
// subscribe to).

import { useCallback, useEffect, useRef, useState } from "react";

import {
  type Channel,
  type Download,
  followDownload,
  followJob,
  followQueue,
  followStatus,
  type Job,
  listChannels,
  listQueue,
  listRuns,
  type QueueEntry,
  type RunSummary,
  type Status,
} from "./api";
import { jobNotice } from "./format";

const message = (e: unknown) => (e instanceof Error ? e.message : String(e));

/** The server's current (or last) job, live. */
export function useJob(): Job | null {
  const [job, setJob] = useState<Job | null>(null);
  useEffect(() => followJob(setJob), []);
  return job;
}

/** The models' and GPUs' status, live every couple of seconds. */
export function useStatus(): Status | null {
  const [status, setStatus] = useState<Status | null>(null);
  useEffect(() => followStatus(setStatus), []);
  return status;
}

/** The current (or last) download from a link, live. */
export function useDownload(): Download | null {
  const [download, setDownload] = useState<Download | null>(null);
  useEffect(() => followDownload(setDownload), []);
  return download;
}

/** The queue's entries, live; loaded once at the start too, as the events may come later. */
export function useQueue(): QueueEntry[] {
  const [entries, setEntries] = useState<QueueEntry[]>([]);
  useEffect(() => {
    let live = true;
    let fromEvents = false; // the event stream already delivered a snapshot: the initial load is older
    listQueue()
      .then((list) => {
        if (live && !fromEvents) setEntries(list);
      })
      .catch(() => {});
    const stop = followQueue((next) => {
      fromEvents = true;
      if (live) setEntries(next);
    });
    return () => {
      live = false;
      stop();
    };
  }, []);
  return entries;
}

/** The runs on disk, loaded again whenever the job starts, stops or changes stage. */
export function useRuns(job: Job | null): { runs: RunSummary[]; error: string | null; refresh: () => void } {
  const [runs, setRuns] = useState<RunSummary[]>([]);
  const [error, setError] = useState<string | null>(null);
  const refresh = useCallback(() => {
    listRuns()
      .then((list) => {
        setRuns(list);
        setError(null);
      })
      .catch((e) => setError(`Couldn't load the runs: ${message(e)}`));
  }, []);
  useEffect(refresh, [refresh, job?.run, job?.state, job?.done.length, job?.current]);
  return { runs, error, refresh };
}

/** The channels, loaded again when a job starts or ends (a first run makes one). */
export function useChannels(job: Job | null): { channels: Channel[]; refresh: () => void } {
  const [channels, setChannels] = useState<Channel[]>([]);
  const refresh = useCallback(() => {
    listChannels()
      .then(setChannels)
      .catch(() => setChannels([]));
  }, []);
  useEffect(refresh, [refresh, job?.run, job?.state]);
  return { channels, refresh };
}

/** Date.now(), again every `ms` while `active` (for clocks that tick). */
export function useNow(active: boolean, ms = 1000): number {
  const [now, setNow] = useState(() => Date.now());
  useEffect(() => {
    if (!active) return;
    setNow(Date.now());
    const timer = setInterval(() => setNow(Date.now()), ms);
    return () => clearInterval(timer);
  }, [active, ms]);
  return now;
}

/** The screens, from the address's #: "#/", "#/new", "#/models", "#/review/market", "#/voices/market", "#/shorts/market". */
export type Route =
  | { page: "studio" }
  | { page: "new" }
  | { page: "models" }
  | { page: "review" | "voices" | "shorts"; run: string | null };

export function parseRoute(hash: string): Route {
  const [page, ...rest] = hash.replace(/^#\/?/, "").split("/");
  const run = rest.length ? decodeURIComponent(rest.join("/")) || null : null;
  if (page === "new") return { page: "new" };
  if (page === "models") return { page: "models" };
  if (page === "review" || page === "voices" || page === "shorts") return { page, run };
  return { page: "studio" };
}

export function routeHref(route: Route): string {
  if (route.page === "studio") return "#/";
  if (route.page === "new") return "#/new";
  if (route.page === "models") return "#/models";
  return `#/${route.page}${route.run ? `/${encodeURIComponent(route.run)}` : ""}`;
}

export function useRoute(): Route {
  const [route, setRoute] = useState(() => parseRoute(window.location.hash));
  useEffect(() => {
    const changed = () => {
      setRoute(parseRoute(window.location.hash));
      window.scrollTo({ top: 0 });
    };
    window.addEventListener("hashchange", changed);
    return () => window.removeEventListener("hashchange", changed);
  }, []);
  return route;
}

export function go(route: Route): void {
  window.location.hash = routeHref(route);
}

/** Browser notifications: whether they're on, and whether this browser allows them at all. */
export type Notices = { on: boolean; allowed: boolean; denied: boolean; toggle: () => void };

/**
 * A browser notification when the job stops running (done, waiting for you, failed) while this tab
 * is in the background, once they're turned on here (remembered). Browsers allow them only on a
 * secure page: http://localhost (the SSH tunnel) is one, a LAN address over http isn't.
 */
export function useNotices(job: Job | null): Notices {
  const allowed = typeof window !== "undefined" && "Notification" in window && window.isSecureContext !== false;
  const [on, setOn] = useState(() => {
    try {
      return allowed && Notification.permission === "granted" && localStorage.getItem("localdub.notify") === "on";
    } catch {
      return false;
    }
  });
  const [denied, setDenied] = useState(() => allowed && Notification.permission === "denied");
  const last = useRef<string | null>(null); // the job (run + start) and its state, as last seen

  useEffect(() => {
    if (!job) return;
    const key = `${job.run}@${job.started_ms}`;
    const before = last.current;
    last.current = `${key}:${job.state}`;
    if (!on || before !== `${key}:running` || job.state === "running" || !document.hidden) return;
    const notice = jobNotice(job);
    if (!notice) return;
    const shown = new Notification(notice.title, { body: notice.body, tag: "localdub" });
    shown.onclick = () => {
      window.focus();
      window.location.hash = notice.hash;
      shown.close();
    };
  }, [job, on]);

  const remember = (value: boolean) => {
    try {
      localStorage.setItem("localdub.notify", value ? "on" : "off");
    } catch {
      // no storage: it lasts until the page is reloaded
    }
    setOn(value);
  };
  const toggle = () => {
    if (!allowed) return;
    if (on) return remember(false);
    void Notification.requestPermission().then((permission) => {
      setDenied(permission === "denied");
      remember(permission === "granted");
    });
  };
  return { on, allowed, denied, toggle };
}

export type Theme = "dark" | "light";

function storedTheme(): Theme | null {
  try {
    const t = localStorage.getItem("localdub.theme");
    return t === "dark" || t === "light" ? t : null;
  } catch {
    return null;
  }
}

/** Dark or light: the system's choice until one is picked here, then that one (remembered). */
export function useTheme(): [Theme, () => void] {
  const system = (): Theme => (window.matchMedia?.("(prefers-color-scheme: light)").matches ? "light" : "dark");
  const [theme, setTheme] = useState<Theme>(() => storedTheme() ?? system());
  useEffect(() => {
    if (storedTheme()) document.documentElement.dataset.theme = theme;
  }, [theme]);
  const toggle = () => {
    const next: Theme = theme === "dark" ? "light" : "dark";
    try {
      localStorage.setItem("localdub.theme", next);
    } catch {
      // no storage: it lasts until the page is reloaded
    }
    document.documentElement.dataset.theme = next;
    setTheme(next);
  };
  return [theme, toggle];
}

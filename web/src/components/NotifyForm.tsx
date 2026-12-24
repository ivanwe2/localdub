// Notifications on your phone: the ntfy topic's address and the page a tap opens. The engine reads
// them from settings.json at every command; this form shows and changes them.

import { type FormEvent, useEffect, useRef, useState } from "react";

import { getNotify, type Notify, type NotifyTest, saveNotify, testNotify } from "../api";
import { ErrorText, message } from "./common";

export default function NotifyForm() {
  const [saved, setSaved] = useState<Notify | null>(null);
  const [base, setBase] = useState<Notify>({ ntfy: "", page_url: "" });
  const [ntfy, setNtfy] = useState("");
  const [pageUrl, setPageUrl] = useState("");
  const [loadError, setLoadError] = useState<string | null>(null);
  const [saving, setSaving] = useState(false);
  const [saveError, setSaveError] = useState<string | null>(null);
  const [justSaved, setJustSaved] = useState(false);
  const [testing, setTesting] = useState(false);
  const [result, setResult] = useState<NotifyTest | null>(null);
  const [testError, setTestError] = useState<string | null>(null);
  // Raised by every edit, save and test: a test answer with an older number is dropped.
  const seq = useRef(0);

  useEffect(() => {
    getNotify()
      .then((n) => {
        // The page's address starts as this page only when neither address is saved yet.
        const start = { ntfy: n.ntfy, page_url: n.page_url || (n.ntfy === "" ? window.location.origin : "") };
        setSaved(n);
        setBase(start);
        setNtfy(start.ntfy);
        setPageUrl(start.page_url);
      })
      .catch((e) => setLoadError(message(e)));
  }, []);

  const changed = ntfy !== base.ntfy || pageUrl !== base.page_url;
  const hasTopic = saved !== null && saved.ntfy !== "";
  const on = saved !== null && saved.ntfy !== "";
  const status = `${justSaved ? "Saved. " : ""}${on ? "Notifications are on." : "Notifications are off."}`;

  /** A field changed: the last test result and the last Save error no longer describe what is typed. */
  function edit(set: (value: string) => void, value: string) {
    seq.current += 1;
    set(value);
    setResult(null);
    setTestError(null);
    setSaveError(null);
    setJustSaved(false);
  }

  async function save(event: FormEvent) {
    event.preventDefault();
    seq.current += 1;
    setSaveError(null);
    setResult(null);
    setTestError(null);
    setJustSaved(false);
    setSaving(true);
    try {
      const r = await saveNotify({ ntfy, page_url: pageUrl });
      setSaved(r);
      setBase({ ntfy: r.ntfy, page_url: r.page_url });
      setNtfy(r.ntfy);
      setPageUrl(r.page_url);
      setJustSaved(true);
    } catch (e) {
      setSaveError(message(e));
    } finally {
      setSaving(false);
    }
  }

  async function sendTest() {
    const mine = ++seq.current;
    setSaveError(null);
    setTestError(null);
    setResult(null);
    setTesting(true);
    try {
      const r = await testNotify();
      if (seq.current === mine) setResult(r);
    } catch (e) {
      if (seq.current === mine) setTestError(message(e));
    } finally {
      setTesting(false);
    }
  }

  return (
    <section className="panel" aria-labelledby="notify" style={{ marginTop: 24 }}>
      <div className="panel-head">
        <h2 id="notify">Notifications on your phone</h2>
      </div>
      <ErrorText error={loadError} />
      {!saved && !loadError && <p className="empty">Reading the settings…</p>}
      {saved && (
        <form className="stack" style={{ gap: 14, marginTop: 14 }} onSubmit={save}>
          <label className="field">
            Topic's address
            <input
              className="mono"
              value={ntfy}
              onChange={(e) => edit(setNtfy, e.target.value)}
              placeholder="https://ntfy.sh/my-topic"
              disabled={saving}
            />
          </label>
          <label className="field">
            This page's address
            <input
              className="mono"
              value={pageUrl}
              onChange={(e) => edit(setPageUrl, e.target.value)}
              placeholder="http://localhost:8080"
              disabled={saving}
            />
            <small>What a tap on the message opens.</small>
          </label>
          <div className="row">
            <button type="submit" className="btn primary" disabled={saving}>
              {saving ? "Saving…" : "Save"}
            </button>
            <button
              type="button"
              className="btn"
              onClick={sendTest}
              disabled={!hasTopic || changed || testing || saving}
            >
              {testing ? "Sending…" : "Send a test"}
            </button>
            {changed && ntfy !== "" && <span className="small faint">Save first, then send a test.</span>}
          </div>
          <p className={on ? "small ok-text" : "small faint"} style={{ margin: 0 }}>
            {status}
          </p>
          {result && (
            <p className={result.ok ? "small ok-text" : "small error"} role="status" style={{ margin: 0 }}>
              {result.ok
                ? "ntfy took the message, so look at your phone. If nothing came, subscribe to the topic in the ntfy app."
                : `Not sent: ${result.detail}`}
            </p>
          )}
          <ErrorText error={saveError ?? testError} />
          <p className="small faint" style={{ margin: 0 }}>
            Install the ntfy app on your phone and subscribe to the same topic. Anyone who knows an ntfy.sh topic's name can
            read it, so pick one nobody would guess. Empty the topic to turn notifications off.
          </p>
        </form>
      )}
    </section>
  );
}

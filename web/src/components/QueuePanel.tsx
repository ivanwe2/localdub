// The queue: the videos and links waiting their turn, in run order, and what can be done with them.

import { useState } from "react";

import { continueInQueue, type QueueEntry, removeFromQueue, reorderQueue } from "../api";
import { moveEntry, queueStateText } from "../format";
import { routeHref } from "../hooks";
import { ErrorText, message } from "./common";

type QueuePanelProps = { entries: QueueEntry[]; onChange?: () => void };

export default function QueuePanel({ entries, onChange }: QueuePanelProps) {
  if (entries.length === 0) return null;
  const ids = entries.map((e) => e.id);
  return (
    <section className="panel" aria-labelledby="queue" style={{ marginTop: 24 }}>
      <div className="panel-head" style={{ alignItems: "center" }}>
        <div className="row" style={{ gap: 12 }}>
          <h2 id="queue" style={{ margin: 0, fontSize: 20 }}>
            Queue
          </h2>
          <div className="kicker">{entries.length === 1 ? "1 entry" : `${entries.length} entries`}</div>
        </div>
      </div>
      <div style={{ marginTop: 14 }}>
        {entries.map((entry, i) => (
          <QueueRow
            key={entry.id}
            entry={entry}
            place={i + 1}
            count={entries.length}
            ids={ids}
            onChange={onChange}
          />
        ))}
      </div>
    </section>
  );
}

type QueueRowProps = {
  entry: QueueEntry;
  place: number;
  count: number;
  ids: string[];
  onChange?: () => void;
};

function QueueRow({ entry, place, count, ids, onChange }: QueueRowProps) {
  const [error, setError] = useState<string | null>(null);
  const [pending, setPending] = useState(false); // one of the row's actions is on its way
  const source = entry.video ? fileName(entry.video) : entry.url;
  const canTakeOut = entry.state !== "running" && entry.state !== "downloading";

  async function act(action: () => Promise<unknown>) {
    if (pending) return; // one request per gesture: the buttons are disabled while it goes
    setError(null);
    setPending(true);
    try {
      await action();
      onChange?.();
    } catch (e) {
      setError(message(e));
    } finally {
      setPending(false);
    }
  }

  return (
    <article className="video-row">
      <span className="mono muted" style={{ flex: "0 0 auto" }}>
        {place}
      </span>
      <span className="name">{entry.name}</span>
      <span className="small muted">{entry.channel}</span>
      {source && <span className="small mono muted" style={{ overflowWrap: "anywhere" }}>{source}</span>}
      {entry.no_review && <span className="chip">no reviews</span>}
      {entry.shorts_only && <span className="chip">Shorts only</span>}
      {entry.shorts > 0 && <span className="chip">{entry.shorts} Shorts</span>}
      <span className="small">{queueStateText(entry)}</span>
      <div className="row" style={{ gap: 6, flex: "0 0 auto" }}>
        <button
          type="button"
          className="btn small"
          aria-label="Move up"
          disabled={pending || place === 1}
          onClick={() => act(() => reorderQueue(moveEntry(ids, entry.id, -1)))}
        >
          ↑
        </button>
        <button
          type="button"
          className="btn small"
          aria-label="Move down"
          disabled={pending || place === count}
          onClick={() => act(() => reorderQueue(moveEntry(ids, entry.id, 1)))}
        >
          ↓
        </button>
        {entry.state === "waiting" && (entry.waiting_for === "review1" || entry.waiting_for === "review2") && (
          <a className="btn go small" href={routeHref({ page: "review", run: entry.name })}>
            Review
          </a>
        )}
        {entry.state === "waiting" && entry.waiting_for === "shorts" && (
          <a className="btn go small" href={routeHref({ page: "shorts", run: entry.name })}>
            Pick the Shorts
          </a>
        )}
        {entry.state === "failed" && (
          <button type="button" className="btn small" disabled={pending} onClick={() => act(() => continueInQueue(entry.id))}>
            Try again
          </button>
        )}
        {canTakeOut && (
          <button type="button" className="btn small" disabled={pending} onClick={() => act(() => removeFromQueue(entry.id))}>
            Take out
          </button>
        )}
      </div>
      {error && (
        <div style={{ flex: "1 1 100%" }}>
          <ErrorText error={error} />
        </div>
      )}
    </article>
  );
}

/** The last piece of a path: "/root/dub/videos/market.mp4" → "market.mp4". */
function fileName(path: string): string {
  return path.split(/[\\/]/).pop() || path;
}

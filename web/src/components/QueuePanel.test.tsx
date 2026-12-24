// @vitest-environment jsdom
// The queue panel in a simulated browser: what it shows and what it sends.

import { cleanup, fireEvent, render, screen, waitFor, within } from "@testing-library/react";
import { afterEach, describe, expect, it, vi } from "vitest";

import type { QueueEntry } from "../api";
import QueuePanel from "./QueuePanel";

type Sent = { method: string; url: string; body: string | null };

/** A fake server: `routes` maps "METHOD /api/…" to a JSON answer or a status; every request is recorded. */
function serve(routes: Record<string, unknown>): Sent[] {
  const sent: Sent[] = [];
  vi.stubGlobal(
    "fetch",
    vi.fn(async (input: string, init?: RequestInit) => {
      const method = init?.method ?? "GET";
      const url = String(input);
      sent.push({ method, url, body: typeof init?.body === "string" ? init.body : null });
      const key = `${method} ${url}`;
      if (!(key in routes)) return new Response("not here", { status: 404 });
      const answer = routes[key];
      if (answer === 204) return new Response(null, { status: 204 });
      return new Response(typeof answer === "string" ? answer : JSON.stringify(answer), { status: 200 });
    }),
  );
  return sent;
}

afterEach(() => {
  cleanup();
  vi.unstubAllGlobals();
});

const entry = (over: Partial<QueueEntry>): QueueEntry => ({
  id: "q1",
  name: "market",
  channel: "studio",
  video: "/root/dub/videos/market.mp4",
  url: null,
  no_review: false,
  shorts: 0,
  shorts_only: false,
  source: null,
  target: null,
  speaker: null,
  state: "queued",
  waiting_for: null,
  error: null,
  added_ms: 1766000000000,
  ...over,
});

describe("Queue panel", () => {
  it("renders nothing while the queue is empty", () => {
    const { container } = render(<QueuePanel entries={[]} />);
    expect(container.innerHTML).toBe("");
  });

  it("shows each entry's place, name and state", () => {
    serve({});
    render(
      <QueuePanel
        entries={[
          entry({ id: "q1", name: "market", state: "queued" }),
          entry({ id: "q2", name: "beach", state: "running" }),
          entry({ id: "q3", name: "intro", state: "waiting", waiting_for: "review1" }),
        ]}
      />,
    );
    expect(screen.getByRole("heading", { name: "Queue" })).toBeTruthy();
    expect(screen.getByText("3 entries")).toBeTruthy();
    expect(screen.getByText("market")).toBeTruthy();
    expect(screen.getByText("in line")).toBeTruthy();
    expect(screen.getByText("beach")).toBeTruthy();
    expect(screen.getByText("on air")).toBeTruthy();
    expect(screen.getByText("intro")).toBeTruthy();
    expect(screen.getByText("waits for review 1")).toBeTruthy();
    // each entry's place, in its own row
    const rows = screen.getAllByRole("article");
    expect(rows).toHaveLength(3);
    expect(within(rows[0]).getByText("1", { exact: true })).toBeTruthy();
    expect(within(rows[1]).getByText("2", { exact: true })).toBeTruthy();
    expect(within(rows[2]).getByText("3", { exact: true })).toBeTruthy();
  });

  it("Move down puts the entry one place later", async () => {
    const sent = serve({
      "PUT /api/queue/order": {
        next_id: 3,
        entries: [entry({ id: "q2", name: "beach" }), entry({ id: "q1", name: "market" })],
      },
    });
    const onChange = vi.fn();
    render(
      <QueuePanel
        entries={[entry({ id: "q1", name: "market" }), entry({ id: "q2", name: "beach" })]}
        onChange={onChange}
      />,
    );
    const moves = screen.getAllByRole("button", { name: "Move down" });
    expect((moves[1] as HTMLButtonElement).disabled).toBe(true);
    fireEvent.click(moves[0]);
    await waitFor(() => expect(onChange).toHaveBeenCalled());
    const put = sent.find((s) => s.method === "PUT")!;
    expect(put.url).toBe("/api/queue/order");
    expect(JSON.parse(put.body!)).toEqual({ ids: ["q2", "q1"] });
  });

  it("Take out sends a DELETE and isn't offered for a running entry", async () => {
    const sent = serve({ "DELETE /api/queue/q2": 204 });
    const onChange = vi.fn();
    render(
      <QueuePanel
        entries={[entry({ id: "q1", name: "beach", state: "running" }), entry({ id: "q2", name: "market" })]}
        onChange={onChange}
      />,
    );
    const buttons = screen.getAllByRole("button", { name: "Take out" });
    expect(buttons).toHaveLength(1);
    fireEvent.click(buttons[0]);
    await waitFor(() => expect(onChange).toHaveBeenCalled());
    expect(sent.find((s) => s.method === "DELETE")?.url).toBe("/api/queue/q2");
  });

  it("a waiting entry links to its review", () => {
    serve({});
    render(
      <QueuePanel
        entries={[
          entry({ id: "q1", name: "market", state: "waiting", waiting_for: "review2" }),
          entry({ id: "q2", name: "beach", state: "waiting", waiting_for: "shorts" }),
        ]}
      />,
    );
    expect(screen.getByRole("link", { name: "Review" }).getAttribute("href")).toBe("#/review/market");
    expect(screen.getByRole("link", { name: "Pick the Shorts" }).getAttribute("href")).toBe("#/shorts/beach");
  });

  it("Try again puts a failed entry back in line", async () => {
    const sent = serve({ "POST /api/queue/q3/continue": entry({ id: "q3", name: "intro" }) });
    const onChange = vi.fn();
    render(<QueuePanel entries={[entry({ id: "q3", name: "intro", state: "failed", error: "it broke" })]} onChange={onChange} />);
    fireEvent.click(screen.getByRole("button", { name: "Try again" }));
    await waitFor(() => expect(onChange).toHaveBeenCalled());
    expect(sent.find((s) => s.method === "POST")?.url).toBe("/api/queue/q3/continue");
  });
});

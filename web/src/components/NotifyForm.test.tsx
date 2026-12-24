// @vitest-environment jsdom
// The notification form in a simulated browser: what it shows and what it sends.

import { cleanup, fireEvent, render, screen, waitFor } from "@testing-library/react";
import { afterEach, describe, expect, it, vi } from "vitest";

import NotifyForm from "./NotifyForm";

type Sent = { method: string; url: string; body: string | null };

/** A route's answer: a plain JSON value (200), a plain string (200), `{ status, body }`, or a Promise of one. */
type Answer = unknown;

/** A fake server: `routes` maps "METHOD /api/…" to an answer; every request is recorded. */
function serve(routes: Record<string, Answer>): Sent[] {
  const sent: Sent[] = [];
  vi.stubGlobal(
    "fetch",
    vi.fn(async (input: string, init?: RequestInit) => {
      const method = init?.method ?? "GET";
      const url = String(input);
      sent.push({ method, url, body: typeof init?.body === "string" ? init.body : null });
      const key = `${method} ${url}`;
      if (!(key in routes)) return new Response("not here", { status: 404 });
      const answer = await routes[key];
      if (typeof answer === "object" && answer !== null && "status" in answer) {
        const a = answer as { status: number; body?: unknown };
        return new Response(typeof a.body === "string" ? a.body : JSON.stringify(a.body ?? ""), { status: a.status });
      }
      return new Response(typeof answer === "string" ? answer : JSON.stringify(answer), { status: 200 });
    }),
  );
  return sent;
}

/** A promise the test resolves itself, to hold a fetch answer back. */
function hold() {
  let resolve!: (value: unknown) => void;
  const promise = new Promise<unknown>((r) => (resolve = r));
  return { promise, resolve };
}

afterEach(() => {
  cleanup();
  vi.unstubAllGlobals();
});

const topic = "https://ntfy.sh/my-topic";
const page = "http://localhost:8080";

const topicField = () => screen.getByLabelText("Topic's address") as HTMLInputElement;
const pageField = () => screen.getByLabelText(/This page's address/) as HTMLInputElement;
const testButton = () => screen.getByRole("button", { name: "Send a test" }) as HTMLButtonElement;

describe("Notify form", () => {
  it("loads and shows the saved values", async () => {
    serve({ "GET /api/notify": { ntfy: topic, page_url: page } });
    render(<NotifyForm />);
    expect(screen.getByRole("heading", { name: "Notifications on your phone" })).toBeTruthy();
    await waitFor(() => expect(topicField().value).toBe(topic));
    expect(pageField().value).toBe(page);
  });

  it("starts the page's address as window.location.origin when nothing is saved", async () => {
    serve({ "GET /api/notify": { ntfy: "", page_url: "" } });
    render(<NotifyForm />);
    await waitFor(() => expect(pageField().value).toBe(window.location.origin));
    expect(topicField().value).toBe("");
  });

  it("leaves the page's address empty when a topic is saved and no page address is", async () => {
    serve({ "GET /api/notify": { ntfy: topic, page_url: "" } });
    render(<NotifyForm />);
    await waitFor(() => expect(topicField().value).toBe(topic));
    expect(pageField().value).toBe("");
  });

  it("Save sends PUT /api/notify with both fields and shows the saved values and that notifications are on", async () => {
    const sent = serve({
      "GET /api/notify": { ntfy: "", page_url: "" },
      "PUT /api/notify": { ntfy: topic, page_url: page },
    });
    render(<NotifyForm />);
    await waitFor(() => expect(screen.getByLabelText("Topic's address")).toBeTruthy());
    fireEvent.change(topicField(), { target: { value: topic } });
    fireEvent.change(pageField(), { target: { value: page } });
    fireEvent.click(screen.getByRole("button", { name: "Save" }));
    await waitFor(() => expect(screen.getByText("Saved. Notifications are on.")).toBeTruthy());
    const put = sent.find((s) => s.method === "PUT")!;
    expect(put.url).toBe("/api/notify");
    expect(JSON.parse(put.body!)).toEqual({ ntfy: topic, page_url: page });
    expect(topicField().value).toBe(topic);
    expect(pageField().value).toBe(page);
    fireEvent.change(pageField(), { target: { value: "http://localhost:9090" } });
    expect(screen.getByText("Notifications are on.")).toBeTruthy();
  });

  it("an empty topic says notifications are off", async () => {
    serve({
      "GET /api/notify": { ntfy: topic, page_url: page },
      "PUT /api/notify": { ntfy: "", page_url: page },
    });
    render(<NotifyForm />);
    await waitFor(() => expect(topicField().value).toBe(topic));
    fireEvent.change(topicField(), { target: { value: "" } });
    fireEvent.click(screen.getByRole("button", { name: "Save" }));
    await waitFor(() => expect(screen.getByText("Saved. Notifications are off.")).toBeTruthy());
  });

  it("shows notifications are on from the start when a topic is saved", async () => {
    serve({ "GET /api/notify": { ntfy: topic, page_url: page } });
    render(<NotifyForm />);
    await waitFor(() => expect(screen.getByText("Notifications are on.")).toBeTruthy());
  });

  it("shows notifications are off from the start when no topic is saved", async () => {
    serve({ "GET /api/notify": { ntfy: "", page_url: "" } });
    render(<NotifyForm />);
    await waitFor(() => expect(screen.getByText("Notifications are off.")).toBeTruthy());
  });

  it("a 422 shows the server's reason and keeps what was typed", async () => {
    const reason = "The topic's address must start with https://, like https://ntfy.sh/my-topic.";
    serve({
      "GET /api/notify": { ntfy: "", page_url: "" },
      "PUT /api/notify": { status: 422, body: reason },
    });
    render(<NotifyForm />);
    await waitFor(() => expect(screen.getByLabelText("Topic's address")).toBeTruthy());
    fireEvent.change(topicField(), { target: { value: "my-topic" } });
    fireEvent.click(screen.getByRole("button", { name: "Save" }));
    await waitFor(() => expect(screen.getByRole("alert").textContent).toBe(reason));
    expect(topicField().value).toBe("my-topic");
  });

  it("Save shows the spelling the server saved while the PUT body has what was typed", async () => {
    const sent = serve({
      "GET /api/notify": { ntfy: "", page_url: "" },
      "PUT /api/notify": { ntfy: topic, page_url: page },
    });
    render(<NotifyForm />);
    await waitFor(() => expect(screen.getByLabelText("Topic's address")).toBeTruthy());
    fireEvent.change(topicField(), { target: { value: "  https://ntfy.sh/my-topic/ " } });
    fireEvent.change(pageField(), { target: { value: "http://localhost:8080/" } });
    fireEvent.click(screen.getByRole("button", { name: "Save" }));
    await waitFor(() => expect(topicField().value).toBe(topic));
    expect(pageField().value).toBe(page);
    const put = sent.find((s) => s.method === "PUT")!;
    expect(JSON.parse(put.body!)).toEqual({ ntfy: "  https://ntfy.sh/my-topic/ ", page_url: "http://localhost:8080/" });
  });

  it("Send a test is disabled with no saved topic and with unsaved changes", async () => {
    serve({ "GET /api/notify": { ntfy: "", page_url: "" } });
    render(<NotifyForm />);
    await waitFor(() => expect(screen.getByLabelText("Topic's address")).toBeTruthy());
    expect(testButton().disabled).toBe(true);
    cleanup();

    serve({ "GET /api/notify": { ntfy: topic, page_url: page } });
    render(<NotifyForm />);
    await waitFor(() => expect(topicField().value).toBe(topic));
    expect(testButton().disabled).toBe(false);
    fireEvent.change(topicField(), { target: { value: "https://ntfy.sh/other" } });
    expect(testButton().disabled).toBe(true);
    expect(screen.getByText("Save first, then send a test.")).toBeTruthy();
  });

  it("Send a test is disabled while saving", async () => {
    const put = hold();
    serve({
      "GET /api/notify": { ntfy: topic, page_url: page },
      "PUT /api/notify": put.promise,
    });
    render(<NotifyForm />);
    await waitFor(() => expect(topicField().value).toBe(topic));
    fireEvent.click(screen.getByRole("button", { name: "Save" }));
    await waitFor(() => expect(screen.getByRole("button", { name: "Saving…" })).toBeTruthy());
    expect(testButton().disabled).toBe(true);
    put.resolve({ ntfy: topic, page_url: page });
    await waitFor(() => expect(testButton().disabled).toBe(false));
  });

  it("the hint shows only with unsaved changes and a topic", async () => {
    serve({ "GET /api/notify": { ntfy: "", page_url: "" } });
    render(<NotifyForm />);
    await waitFor(() => expect(screen.getByLabelText("Topic's address")).toBeTruthy());
    fireEvent.change(pageField(), { target: { value: "http://localhost:9090" } });
    expect(screen.queryByText("Save first, then send a test.")).toBeNull();
    fireEvent.change(topicField(), { target: { value: topic } });
    expect(screen.getByText("Save first, then send a test.")).toBeTruthy();
  });

  it("Send a test sends POST /api/notify/test and shows the ok text", async () => {
    const sent = serve({
      "GET /api/notify": { ntfy: topic, page_url: page },
      "POST /api/notify/test": { ok: true, detail: "" },
    });
    render(<NotifyForm />);
    await waitFor(() => expect(topicField().value).toBe(topic));
    fireEvent.click(testButton());
    await waitFor(() => expect(screen.getByRole("status").textContent).toContain("ntfy took the message"));
    expect(screen.getByRole("status").textContent).toContain("subscribe to the topic in the ntfy app");
    const post = sent.find((s) => s.method === "POST")!;
    expect(post.url).toBe("/api/notify/test");
    expect(post.body).toBeNull();
  });

  it("Send a test shows the reason when ntfy refused the message", async () => {
    serve({
      "GET /api/notify": { ntfy: topic, page_url: page },
      "POST /api/notify/test": { ok: false, detail: "ntfy answered HTTP 403" },
    });
    render(<NotifyForm />);
    await waitFor(() => expect(topicField().value).toBe(topic));
    fireEvent.click(testButton());
    await waitFor(() => expect(screen.getByRole("status").textContent).toBe("Not sent: ntfy answered HTTP 403"));
  });

  it("a test answer that arrives after a field changed is dropped and Sending… ends", async () => {
    const post = hold();
    serve({
      "GET /api/notify": { ntfy: topic, page_url: page },
      "POST /api/notify/test": post.promise,
    });
    render(<NotifyForm />);
    await waitFor(() => expect(topicField().value).toBe(topic));
    fireEvent.click(testButton());
    await waitFor(() => expect(screen.getByRole("button", { name: "Sending…" })).toBeTruthy());
    fireEvent.change(topicField(), { target: { value: "https://ntfy.sh/other" } });
    post.resolve({ ok: true, detail: "" });
    await waitFor(() => expect(screen.queryByRole("button", { name: "Sending…" })).toBeNull());
    expect(screen.queryByRole("status")).toBeNull();
  });

  it("a test error that arrives after a field changed is dropped", async () => {
    const post = hold();
    serve({
      "GET /api/notify": { ntfy: topic, page_url: page },
      "POST /api/notify/test": post.promise,
    });
    render(<NotifyForm />);
    await waitFor(() => expect(topicField().value).toBe(topic));
    fireEvent.click(testButton());
    await waitFor(() => expect(screen.getByRole("button", { name: "Sending…" })).toBeTruthy());
    fireEvent.change(topicField(), { target: { value: "https://ntfy.sh/other" } });
    post.resolve({ status: 500, body: "the engine said nothing" });
    await waitFor(() => expect(screen.queryByRole("button", { name: "Sending…" })).toBeNull());
    expect(screen.queryByRole("alert")).toBeNull();
  });

  it("a test answer that arrives after Save was clicked is dropped", async () => {
    const post = hold();
    serve({
      "GET /api/notify": { ntfy: topic, page_url: page },
      "PUT /api/notify": { ntfy: topic, page_url: page },
      "POST /api/notify/test": post.promise,
    });
    render(<NotifyForm />);
    await waitFor(() => expect(topicField().value).toBe(topic));
    fireEvent.click(testButton());
    await waitFor(() => expect(screen.getByRole("button", { name: "Sending…" })).toBeTruthy());
    fireEvent.click(screen.getByRole("button", { name: "Save" }));
    await waitFor(() => expect(screen.getByText("Saved. Notifications are on.")).toBeTruthy());
    post.resolve({ ok: true, detail: "" });
    await waitFor(() => expect(screen.queryByRole("button", { name: "Sending…" })).toBeNull());
    expect(screen.queryByRole("status")).toBeNull();
  });

  it("a field change clears an old Save error", async () => {
    const reason = "The topic's address must start with https://, like https://ntfy.sh/my-topic.";
    serve({
      "GET /api/notify": { ntfy: topic, page_url: page },
      "PUT /api/notify": { status: 422, body: reason },
    });
    render(<NotifyForm />);
    await waitFor(() => expect(topicField().value).toBe(topic));
    fireEvent.change(topicField(), { target: { value: "my-topic" } });
    fireEvent.click(screen.getByRole("button", { name: "Save" }));
    await waitFor(() => expect(screen.getByRole("alert").textContent).toBe(reason));
    fireEvent.change(topicField(), { target: { value: topic } });
    expect(screen.queryByRole("alert")).toBeNull();
  });

  it("Send a test clears an old Save error so its own error shows", async () => {
    serve({
      "GET /api/notify": { ntfy: topic, page_url: page },
      "PUT /api/notify": { status: 500, body: "settings.json can't be read" },
      "POST /api/notify/test": { status: 500, body: "the engine said nothing" },
    });
    render(<NotifyForm />);
    await waitFor(() => expect(topicField().value).toBe(topic));
    fireEvent.click(screen.getByRole("button", { name: "Save" }));
    await waitFor(() => expect(screen.getByRole("alert").textContent).toBe("settings.json can't be read"));
    fireEvent.click(testButton());
    await waitFor(() => expect(screen.getByRole("alert").textContent).toBe("the engine said nothing"));
  });
});

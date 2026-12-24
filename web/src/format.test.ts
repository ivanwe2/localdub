// @vitest-environment jsdom

import { act, cleanup, renderHook } from "@testing-library/react";
import { afterEach, describe, expect, it, vi } from "vitest";

import * as api from "./api";
import { type Channel, fileUrl, type Job, type Language, type QueueEntry } from "./api";
import { useQueue } from "./hooks";
import {
  approve,
  canContinueInQueue,
  channelPair,
  defaultTarget,
  dictionaryNote,
  downloadText,
  findChannel,
  moveEntry,
  nameFromLink,
  nameFromTitle,
  partShare,
  languageFields,
  likenessShare,
  queueEntryFor,
  queueStateText,
  setVoiceLine,
  stretch,
  voiceLine,
  candidates,
  formatBytes,
  formatSeconds,
  jobNotice,
  priceText,
  usd,
  sparkline,
  progress,
  suggestName,
  toggleCandidate,
  uploadName,
  waitingText,
} from "./format";

afterEach(() => {
  cleanup();
  vi.restoreAllMocks();
});

const job = (over: Partial<Job>): Job => ({
  run: "market",
  state: "running",
  stages: ["prep", "separate", "transcribe", "mix"],
  done: [],
  current: null,
  waiting_for: null,
  error: null,
  calls: [],
  log: [],
  started_ms: 0,
  ended_ms: null,
  stage_started_ms: null,
  timings: {},
  progress: null,
  ...over,
});

describe("formatSeconds", () => {
  it("shows minutes and seconds, and hours when there are any", () => {
    expect(formatSeconds(0)).toBe("0:00");
    expect(formatSeconds(170)).toBe("2:50");
    expect(formatSeconds(1804.8)).toBe("30:05");
    expect(formatSeconds(3725)).toBe("1:02:05");
  });
});

describe("formatBytes", () => {
  it("shows gigabytes, megabytes or kilobytes", () => {
    expect(formatBytes(14_971_568_128)).toBe("15.0 GB");
    expect(formatBytes(5_000_000)).toBe("5 MB");
    expect(formatBytes(1_400)).toBe("1 kB");
  });
});

describe("sparkline", () => {
  it("draws the values left to right, the largest at the top", () => {
    expect(sparkline([0, 50, 100], 100, 20)).toBe("0.0,20.0 50.0,10.0 100.0,0.0");
  });

  it("needs two values, and copes with all zeros", () => {
    expect(sparkline([7], 100, 20)).toBe("");
    expect(sparkline([0, 0], 10, 10)).toBe("0.0,10.0 10.0,10.0");
  });
});

describe("progress", () => {
  it("is the finished share of the stages", () => {
    expect(progress(job({}))).toBe(0);
    expect(progress(job({ done: ["prep", "separate"] }))).toBe(0.5);
  });

  it("is complete when the job is done, and 0 before the stages are known", () => {
    expect(progress(job({ state: "done", done: ["prep"] }))).toBe(1);
    expect(progress(job({ stages: [] }))).toBe(0);
  });
});

describe("suggestName", () => {
  it("makes a safe run name from the video's file name", () => {
    expect(suggestName("/videos/My Video (1).mp4")).toBe("My-Video-1");
    expect(suggestName("C:\\clips\\market.en.mp4")).toBe("market.en");
    expect(suggestName("/root/dub/Пазар в София.mp4")).toBe("Пазар-в-София");
    expect(suggestName("/x/--weird--.mkv")).toBe("weird");
    expect(suggestName("")).toBe("");
  });

  it("keeps at most 64 characters", () => {
    expect(suggestName(`/v/${"a".repeat(100)}.mp4`)).toHaveLength(64);
  });
});

describe("jobNotice", () => {
  it("tells what a job that stopped running needs, and which screen to open", () => {
    expect(jobNotice(job({}))).toBeNull();
    expect(jobNotice(job({ state: "waiting", waiting_for: { kind: "review2", file: "/r2.txt" } }))).toEqual({
      title: "market: your turn",
      body: "Review 2 of 2 (the translation)",
      hash: "#/review/market",
    });
    expect(jobNotice(job({ state: "waiting", waiting_for: { kind: "voice", file: "/v.json" } }))?.hash).toBe("#/voices/market");
    expect(jobNotice(job({ state: "failed", error: "no voice sample" }))).toMatchObject({ title: "market: stopped", body: "no voice sample" });
    expect(jobNotice(job({ state: "done" }))?.title).toBe("market: done");
  });
});

describe("waitingText", () => {
  it("says what the job waits for", () => {
    expect(waitingText(job({ waiting_for: { kind: "review1", file: "/r1.txt" } }))).toBe(
      "Review 1 of 2 (the transcript)",
    );
    expect(waitingText(job({ waiting_for: { kind: "shorts", file: "/c.txt" } }))).toBe(
      "Pick the Shorts",
    );
  });
});

describe("uploadName", () => {
  it("cleans the name like run names and keeps the extension in lower case", () => {
    expect(uploadName("My Video (1).MP4")).toBe("My-Video-1.mp4");
    expect(uploadName("Пазар в София.mkv")).toBe("Пазар-в-София.mkv");
    expect(uploadName("market.en.mp4")).toBe("market.en.mp4");
    expect(uploadName("(((.mp4")).toBe("video.mp4");
  });
});

describe("approve", () => {
  it("sets the status line to approved, wherever it is", () => {
    expect(approve("status: pending\n# notes\n[1] BG: x")).toBe("status: approved\n# notes\n[1] BG: x");
    expect(approve("\nStatus: Pending\nrest")).toBe("\nstatus: approved\nrest");
  });

  it("adds one if the file has none", () => {
    expect(approve("[1] BG: x")).toBe("status: approved\n[1] BG: x");
  });
});

// as the engine writes it (src/localdub/shorts.py, write_candidates)
const CANDIDATES = `status: pending
# Shorts candidates, strongest first. Mark the ones to render with an x, like [x] (3 is a good number),
# set the first line to 'status: approved', save, and run 'localdub shorts market --lang dub' again.

[ ] 1   00:10-00:40 (30s)   sentences 3-9   "The Price is a Joke"
    hook:   a surprising price
    why:    stands alone
    screen: market stalls

[x] 2   01:05-01:47 (42s)   sentences 12-20   "Don't Touch the Outlets!"
    hook:   a warning
`;

describe("candidates", () => {
  it("lists the candidates with their marks, titles and details", () => {
    const found = candidates(CANDIDATES);

    expect(found.map((c) => [c.n, c.picked, c.title, c.when])).toEqual([
      [1, false, "The Price is a Joke", "00:10-00:40 (30s)"],
      [2, true, "Don't Touch the Outlets!", "01:05-01:47 (42s)"],
    ]);
    expect(found[0].details).toEqual(["hook:   a surprising price", "why:    stands alone", "screen: market stalls"]);
  });

  it("switches a candidate's mark and nothing else", () => {
    const [first, second] = candidates(CANDIDATES);
    const toggled = toggleCandidate(toggleCandidate(CANDIDATES, first.line), second.line);

    expect(candidates(toggled).map((c) => c.picked)).toEqual([true, false]);
    expect(toggled.replace("[x] 1", "[ ] 1").replace("[ ] 2", "[x] 2")).toBe(CANDIDATES);
  });
});

describe("fileUrl", () => {
  it("encodes the run's name and each part of the path", () => {
    expect(fileUrl("market", "shorts/dub/short-1-the price.mp4")).toBe(
      "/files/market/shorts/dub/short-1-the%20price.mp4",
    );
    expect(fileUrl("пазар", "пазар.en.mp4")).toBe(
      `/files/${encodeURIComponent("пазар")}/${encodeURIComponent("пазар.en.mp4")}`,
    );
  });
});

describe("a new channel's languages", () => {
  const channels: Channel[] = [
    { name: "friend", source: "bg", target: "en", source_name: "Bulgarian", target_name: "English", speaker: null, has_voice: true },
  ];
  const language = (code: string, dub: boolean, installed = true): Language => ({
    code,
    name: code.toUpperCase(),
    dub,
    dictionary: `${code}_XX`,
    dictionary_installed: installed,
    apt: `hunspell-${code}`,
  });

  it("are sent only for a channel that doesn't exist yet", () => {
    expect(languageFields(" friend ", channels, "de", "es", "woman")).toEqual({});
    expect(languageFields("market", channels, "de", "es", "")).toEqual({ source: "de", target: "es" });
    expect(languageFields("market", channels, "de", "es", "woman")).toEqual({ source: "de", target: "es", speaker: "woman" });
    expect(findChannel("friend", channels)?.target_name).toBe("English");
  });

  it("Shorts only needs the video's language; a channel that made only Shorts gets its dub language once", () => {
    const clips: Channel = { name: "clips", source: "de", target: null, source_name: "German", target_name: null, speaker: null, has_voice: false };
    expect(languageFields("market", channels, "de", "es", "woman", true)).toEqual({ source: "de" });
    expect(languageFields("clips", [clips], "", "en", "", true)).toEqual({});
    expect(languageFields("clips", [clips], "", "en", "man")).toEqual({ target: "en", speaker: "man" });
    expect(channelPair(clips)).toBe("DE · Shorts only");
    expect(channelPair(channels[0])).toMatch(/^[A-Z]+ → [A-Z]+$/);
  });

  it("start with English as the dub language if the voice model speaks it", () => {
    expect(defaultTarget([language("bg", false), language("de", true), language("en", true)])).toBe("en");
    expect(defaultTarget([language("bg", false), language("de", true)])).toBe("de");
    expect(defaultTarget([])).toBe("");
  });

  it("say when a dictionary is missing and how to install it", () => {
    expect(dictionaryNote(language("de", true))).toBe("");
    expect(dictionaryNote(language("de", true, false))).toBe(" (dictionary missing: apt-get install hunspell-de)");
    expect(dictionaryNote({ ...language("xx", false, false), dictionary: null })).toBe(" (no spelling check)");
  });
});

describe("the voice picker", () => {
  const REVIEW = "status: pending\n# Voice sample: candidates…\n#   2. 00:40-00:52\nvoice: auto\n\n[3] 00:12   unknown: x\nBG: …\n";

  it("reads and sets review 1's voice line, and nothing else", () => {
    expect(voiceLine(REVIEW)).toBe("auto");
    const set = setVoiceLine(REVIEW, "2");
    expect(voiceLine(set)).toBe("2");
    expect(set.replace("voice: 2", "voice: auto")).toBe(REVIEW);
    expect(voiceLine("status: pending\n[1] BG: x\n")).toBeNull();
    expect(setVoiceLine("status: pending\n", "2")).toBe("status: pending\n");
  });

  it("spreads likeness scores over the bar and writes stretches as timecodes", () => {
    expect([0.7, 0.8, 0.9, 0.97, 1.2].map(likenessShare).map((x) => Math.round(x * 100))).toEqual([0, 0, 50, 85, 100]);
    expect(stretch(80.2, 97.6)).toBe("01:20–01:38");
  });
});

describe("downloads", () => {
  const d = { part: 1, parts: 2, downloaded_bytes: 45e6, total_bytes: 100e6, speed_bps: 12e6, eta_s: 42 };

  it("says which file is coming and how far it is", () => {
    expect(partShare(d)).toBe(0.45);
    expect(downloadText(d)).toBe("Downloading the picture: 45% of 100 MB · 12 MB/s · 0:42 left");
    expect(downloadText({ ...d, part: 2, downloaded_bytes: 1e6, total_bytes: 4e6, eta_s: null })).toBe(
      "Downloading the sound: 25% of 4 MB · 12 MB/s",
    );
    expect(downloadText({ ...d, parts: 1, speed_bps: null })).toBe("Downloading: 45% of 100 MB · 0:42 left");
  });

  it("before the first byte, and at the end while yt-dlp puts the parts together", () => {
    expect(downloadText({ ...d, part: 0 })).toBe("Looking up the video…");
    expect(partShare({ ...d, total_bytes: null })).toBe(0);
    expect(downloadText({ ...d, part: 2, downloaded_bytes: 4e6, total_bytes: 4e6 })).toBe(
      "Putting the picture and the sound together…",
    );
    expect(downloadText({ ...d, parts: 1, downloaded_bytes: 100e6 })).toBe("Finishing…");
  });

  it("suggests a run name from the title", () => {
    expect(nameFromTitle("Me at the zoo!")).toBe("Me-at-the-zoo");
    expect(nameFromTitle("Пазарът в събота | част 2")).toBe("Пазарът-в-събота-част-2");
  });
});

describe("money", () => {
  it("costs and prices read well at any size", () => {
    expect(usd(1.234)).toBe("$1.23");
    expect(usd(0.42)).toBe("$0.42");
    expect(usd(0.0025)).toBe("$0.0025");
    expect(priceText({ in: 2, out: 10 })).toBe("$2 in · $10 out per M tokens");
    expect(priceText({ in: 0.05, out: 0.2 })).toBe("$0.05 in · $0.2 out per M tokens");
  });
});

describe("useQueue", () => {
  it("keeps an event's newer entries when the initial load finishes later", async () => {
    let finishInitialLoad!: (entries: QueueEntry[]) => void;
    let onEntries!: (entries: QueueEntry[]) => void;
    vi.spyOn(api, "listQueue").mockReturnValue(
      new Promise((resolve) => {
        finishInitialLoad = resolve;
      }),
    );
    vi.spyOn(api, "followQueue").mockImplementation((callback) => {
      onEntries = callback;
      return () => {};
    });

    const { result } = renderHook(() => useQueue());
    const newer: QueueEntry[] = [
      { id: "q1", name: "first", channel: "studio", video: null, url: null, no_review: false, shorts: 0, shorts_only: false, source: null, target: null, speaker: null, state: "queued", waiting_for: null, error: null, added_ms: 1 },
      { id: "q2", name: "second", channel: "studio", video: null, url: null, no_review: false, shorts: 0, shorts_only: false, source: null, target: null, speaker: null, state: "queued", waiting_for: null, error: null, added_ms: 2 },
    ];
    act(() => onEntries(newer));
    expect(result.current).toEqual(newer);

    await act(async () => finishInitialLoad([newer[0]]));

    expect(result.current).toEqual(newer);
  });
});

describe("the queue", () => {
  const entry = (over: Partial<QueueEntry>): QueueEntry => ({
    id: "q1",
    name: "market",
    channel: "mychannel",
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

  it("makes a run name from a link", () => {
    expect(nameFromLink("https://www.youtube.com/watch?v=abc123XYZ")).toBe("yt-abc123XYZ");
    expect(nameFromLink("https://youtu.be/abc123XYZ?t=10")).toBe("yt-abc123XYZ");
    expect(nameFromLink("https://www.youtube.com/shorts/abc123XYZ")).toBe("yt-abc123XYZ");
    expect(nameFromLink("https://example.org/clips/My Clip (2).mp4")).toBe("My-Clip-2");
    expect(nameFromLink("https://example.org/clips/--odd--")).toBe("odd");
    expect(nameFromLink("not a link")).toBe("");
    expect(nameFromLink("")).toBe("");
  });

  it("keeps a YouTube run name within 64 characters including the prefix", () => {
    const id = "a".repeat(64);
    expect(nameFromLink(`https://youtu.be/${id}`)).toBe(`yt-${"a".repeat(61)}`);
  });

  it("says what a queue entry is doing", () => {
    expect(queueStateText(entry({ state: "queued" }))).toBe("in line");
    expect(queueStateText(entry({ state: "downloading" }))).toBe("downloading");
    expect(queueStateText(entry({ state: "running" }))).toBe("on air");
    expect(queueStateText(entry({ state: "waiting", waiting_for: "review1" }))).toBe("waits for review 1");
    expect(queueStateText(entry({ state: "waiting", waiting_for: "review2" }))).toBe("waits for review 2");
    expect(queueStateText(entry({ state: "waiting", waiting_for: "shorts" }))).toBe("waits for a Shorts pick");
    expect(queueStateText(entry({ state: "waiting", waiting_for: "voice" }))).toBe("waits for a voice pick");
    expect(queueStateText(entry({ state: "waiting", waiting_for: null }))).toBe("waits for you");
    expect(queueStateText(entry({ state: "done" }))).toBe("done");
    expect(queueStateText(entry({ state: "failed", error: "no voice sample" }))).toBe("failed: no voice sample");
    expect(queueStateText(entry({ state: "failed" }))).toBe("failed");
  });

  it("moves an entry up or down, and leaves it alone at the ends", () => {
    const ids = ["q1", "q2", "q3"];
    expect(moveEntry(ids, "q2", -1)).toEqual(["q2", "q1", "q3"]);
    expect(moveEntry(ids, "q2", 1)).toEqual(["q1", "q3", "q2"]);
    expect(moveEntry(ids, "q1", -1)).toEqual(ids);
    expect(moveEntry(ids, "q3", 1)).toEqual(ids);
    expect(moveEntry(ids, "q9", 1)).toEqual(ids);
    expect(ids).toEqual(["q1", "q2", "q3"]);
  });

  it("finds the entry for a run that isn't done yet", () => {
    const entries = [entry({ id: "q1", name: "market", state: "done" }), entry({ id: "q2", name: "market", state: "waiting" })];
    expect(queueEntryFor("market", entries)?.id).toBe("q2");
    expect(queueEntryFor("other", entries)).toBeNull();
    expect(queueEntryFor("market", [entry({ state: "done" })])).toBeNull();
  });

  it("continues only an entry that waits or failed", () => {
    expect(canContinueInQueue(entry({ state: "waiting" }))).toBe(true);
    expect(canContinueInQueue(entry({ state: "failed" }))).toBe(true);
    expect(canContinueInQueue(entry({ state: "queued" }))).toBe(false);
    expect(canContinueInQueue(entry({ state: "running" }))).toBe(false);
    expect(canContinueInQueue(entry({ state: "done" }))).toBe(false);
  });
});

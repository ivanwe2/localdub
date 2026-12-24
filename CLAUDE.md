# localdub: notes for Claude Code

## Working with Ivan (read this first)

- Since Nov 19, 2026 Claude writes the code (Ivan: the learning pace was too slow; he wants the
  project finished so he can start a new one). Explain briefly what each part does and how Rust does
  it (Ivan knows .NET; label C# comparisons as C#), but don't leave gaps for him to fill. Until Nov 19
  he wrote the server's first steps himself (health, runs list, events, runner, job).
- Since Nov 19 Claude also commits, pushes, opens the PRs and merges them once CI is green, without
  waiting for Ivan's review (his call: "no need to wait for my reviews"). Still: never merge red CI,
  never force-push `main`, and tell him what was merged.
- When he has to run something, say exactly which command and where: laptop PowerShell, CT 103
  (`root@llama-cpp`), or the Proxmox host. One step at a time; wait for the output.
- Explain as the work goes, briefly: what each part does and how it fits. No big lectures up front.
- He values directness and precise, concise answers. Don't build things that aren't needed yet.

## What localdub is

Dubs a video into another language in the creator's own cloned voice, keeps the original music and
effects, and cuts Shorts in the dubbed or the original language. Everything runs on local GPUs.
See README.md for the user-facing description.

Pipeline (`src/localdub/run.py`, one resumable command, two review stops):
prep → separate (Demucs) → transcribe (Nemotron via nemo-speech) → spelling (Gemma, guarded by
hunspell) → review 1 → translate (Gemma, sentence budgets, channel glossary/memory) → review 2 →
voice (Qwen3-TTS takes, checked by Nemotron, compared by speaker similarity) → mix (placement,
levels, mux, subtitles). Shorts: `shorts.py` (motion, Gemma vision, ranked candidates, render).

## Layout

| Path | What |
|---|---|
| `src/localdub/run.py` | CLI, the stages, reviews and learning, `check`, `shorts`, `channel`, `languages`, `line` (fix one line of a finished dub: voiced again, re-mixed, its dubbed Shorts re-rendered) commands |
| `src/localdub/languages.py` | the language table (name, ISO 639-2, hunspell dict + apt package, num2words code, separators, abbreviations, calibration sentences, spelling hints); what can be dubbed into is the setting `tts_languages` |
| `src/localdub/llm.py` | model servers: `Server` (one per server, kind `llama-swap` or `openai`: chat with JSON repair and retries, TTS, transcription, separation, unload) and `Models` (the stages' router, by task: `chat_json("text", …)`, `tts`, `transcribe`, `separate`) |
| `src/localdub/models.py` | the five tasks (text, vision, voice, hearing, separation) with what each needs, servers per task (`servers`/`tasks` in settings.json; defaults from `llm_url` + `*_model`), keys (`~/dub/keys.json`, 0600), remote-server detection, thinking levels, `overview()` and `try_task()` for `localdub models [--test]`, ready-made setups (`PRESETS`: openrouter, local; `--preset`) |
| `src/localdub/text.py` | sentences, spelling guard, translation, shortening |
| `src/localdub/segments.py` | a segment's text keys are `src`/`tgt`/`model_tgt`; `upgrade()` renames the pre-0.9.0 `bg`/`en`/`model_en` when old runs are read. Review files mark lines with the channel's codes (`review.label`: `BG:`, `EN:`, `DE:`…) |
| `src/localdub/voice.py` | voice-sample candidates, takes, the take check (`judge`), fitting |
| `src/localdub/speaker.py` | speaker fingerprints (WavLM x-vectors), voiceprint, similarity |
| `src/localdub/mix.py` | placement (late starts), mixing, muxing, subtitles |
| `src/localdub/shorts.py` | motion, vision, candidates, captions, rendering |
| `src/localdub/notify.py` | push messages through ntfy (settings `notify`) when `run`/`shorts`/`voice`/`line` waits or ends after ≥ `min_seconds`; `check --notify` sends a test |
| `src/localdub/review.py`, `media.py`, `asr.py`, `settings.py` | review files, ffmpeg, Nemotron (http or local backend), defaults + channel profiles |
| `tests/` | unit tests; `test_e2e.py` runs whole videos against `tests/fakes/` (fake llama-swap + the real Demucs wrapper; one run http, one local) |
| `deploy/install.sh` | install/update on CT 103 from git into the Demucs venv, plus every language's hunspell dictionary, one package at a time (`LANGS="de fr"`: only those + the channels') |
| `deploy/gpu/` | the GPU box: `llama-swap.yaml` (models + groups), `demucs_server.py` (Demucs over HTTP), `llama-swap.service` |
| `server/src/` | Rust server: `lib.rs` (routes: `/api/…`, `/files/…`, the page), `runs.rs` (runs on disk), `events.rs` (engine `--json` lines), `runner.rs` (runs the engine), `job.rs` (the current run), `start.rs` (POST /api/runs: validation, engine args), `channels.rs` (channels on disk), `voice.rs` (a run's voice samples, picks), `videos.rs` (the videos folder, safe names), `download.rs` (yt-dlp downloads from links: args, its printed lines, finding the file; own slot beside the job), `waveform.rs` (peaks of vocals.wav / music.wav for the timeline), `queue.rs` (the queue's entries and rules, `<home>/queue.json`; its routes and `run_queue`, the task that runs the entries, are in lib.rs), `models.rs` (the Models screen: request checks → `localdub models` args; keys only on stdin), `notify.rs` (the notifications form: checks the ntfy topic's and the page's address, writes only `notify` in settings.json; the test message is the engine's `check --notify`), `main.rs` (env settings); `testdata/fake-localdub.sh`, `testdata/fake-yt-dlp.sh` |
| `deploy/server/` | the web app on a Linux box: `build.sh` (dev container or CI → `dist/localdub-app.tar.gz`: static musl server + page + `BUILD`), `install.sh` (→ `/opt/localdub`, systemd `localdub-server`, 127.0.0.1:8080; refuses while a run or download is going unless `--force`; laptop uses `ssh -N -L 8080:127.0.0.1:8080`), `yt-dlp.sh` (yt-dlp + Deno into /usr/local/bin, checksums checked; `yt-dlp -U` once installed) |
| `Dockerfile`, `compose.yaml`, `deploy/docker/entrypoint.sh` | the one-container image (page + server + engine + ffmpeg + every dictionary + yt-dlp/Deno + the CPU speaker model; `SPEAKER=0` without it; user `localdub`, data in `/data`, `LOCALDUB_LLM_URL` points the engine and the GPU panel at llama-swap); CI `docker.yml` builds and smoke-tests it on PRs, publishes `ghcr.io/ivanwe2/localdub:latest` on merges to main and every Monday |
| `deploy/update.sh` | on CT 103: engine (git pull + venv install), yt-dlp (install/update) and the latest web app from the GitHub release `app` (CI `release.yml` rebuilds it on every merge to main touching server/web/deploy-server) |
| `web/` | React + TypeScript page (Vite), the "control room" look: `src/api.ts` (API types/client), `src/hooks.ts` (live job/status/download, runs, channels, the `#/…` route, theme), `src/App.tsx` (screens), `src/components/` (`OnAir` run as timeline tracks + stage strip, `Console` AI meters + machines, `RunList`, `NewRun` + download box, `ReviewScreen` structured review 1/2 editing, `ShortsScreen` timeline markers + 9:16 preview + sentence cuts, `VoicePicker`/`VoiceScreen`, `ModelsScreen` (servers, the five tasks, thinking levels, Try it), `LineFixer` (a finished dub's lines worth a listen: play original/dub, new words or another take), `QueuePanel` (the queue on the studio page: order, take out, review / try again), `NotifyForm` (*Notifications on your phone*, on the Models screen: ntfy topic, page address, Send a test), `WaveField` background, `Header`), `src/theme.css` (tokens, dark/light), `src/studio.ts` + `src/format.ts` (pure helpers, tested), `components.test.tsx` (jsdom), `public/` (favicon: waveform bars, cream → "on air" orange) |
| `docs/` | `cli.md` the command-line guide for people (jobs step by step, every command, the files you edit, troubleshooting); `images/` the README's screenshots + `studio.gif`; `screenshots/` makes them (`sh docs/screenshots/shots.sh` in the dev container): a made-up home (`demo_home.py`), a stand-in engine and llama-swap, the real server + page in headless Chromium (playwright). Never real media or voices |
| `src/localdub/guide.md`, `skills/localdub/SKILL.md` | the guide for AI agents (`localdub guide` prints it: the loop, exit codes, the files a run waits on, events) and an Agent Skill pointing to it; `tests/test_guide.py` keeps both and `docs/cli.md` in step with the commands |

## Conventions

- Python ≥ 3.10; the core needs only numpy and num2words (+ ffmpeg, hunspell). Optional extra `voice` = transformers.
- CLI exit codes: 0 done, 3 waiting for a human, 1 error. Runs live in `~/dub/runs/NAME/`
  (`state.json` = stages done), channels in `~/dub/channels/NAME/`.
- Tests: `python -m pytest -q -m "not slow"` (seconds); `python -m pytest -q` also runs two
  end-to-end videos against the fakes (~2 min). Keep them green; add a test with each fix.
  CI (GitHub Actions) runs everything on push.
- Public repo: never commit media, transcripts or voice samples of real people. Tests use the
  generated fixture in `tests/fixture.py` with made-up sentences.
- Settings: defaults in `settings.py`; `~/dub/settings.json` overrides only what differs.
- Language-agnostic: nothing may assume Bulgarian → English or the speaker's gender ("the speaker").
  Languages come from `languages.py` and the channel profile (set on the channel's first run with
  `--from/--to`, optional `--speaker man|woman` used only in the translation prompt); profiles from
  before 0.9.0 without `source_lang` are read as bg → en.

## Workflow

- Develop inside the dev container (`.devcontainer/`, VS Code "Reopen in Container"); keep the laptop
  clean. From outside VS Code: `docker exec -u dev -w /workspaces/localdub localdub-dev <command>`.
  Always `-u dev`: without it the command runs as root and leaves root-owned files in the cargo
  build volume, which then breaks `cargo` for Ivan (happened Nov 16; fix: `chown -R dev:dev
  /home/dev/.cargo-target`).
- One branch per meaningful change (`feat/…`, `fix/…`, `chore/…`, `docs/…`), with a commit per
  piece → pull request when the change is useful on its own (e.g. "start a run over HTTP"), not after
  every piece (Ivan, Nov 18: fewer CI waits) → CI green → merge. `main` only takes changes through
  PRs. Conventional commit messages (`feat:`, `fix:`, `ci:`…).
- Rust toolchain pinned in `rust-toolchain.toml`; Rust CI runs `cargo fmt --check`, `cargo clippy`
  (warnings are errors) and `cargo test`.

## Architecture (decided Nov 11–12, 2026)

- **Deployment target**: one CPU-only localdub container (server + UI + engine + ffmpeg + dictionaries,
  speaker model on CPU) configured with one URL and key: **llama-swap** on the GPU box (decided Nov 12,
  replaces the llama.cpp router). llama-swap starts model servers on demand and its `routing` groups
  decide what runs together: `big` (31B models, Demucs: one at a time) and `voicing` (Qwen3-TTS on
  GPU 0 + Nemotron on GPU 1, side by side). Routes: chat `/v1/chat/completions`; TTS
  `/upstream/qwen3-tts/tts`; transcription `/v1/audio/transcriptions` (nemo-speech serve,
  `useModelName: salm`, verbose_json with word times); separation `/upstream/demucs/separate`
  (`deploy/gpu/demucs_server.py`, returns a ZIP of vocals.wav + no_vocals.wav). Status `/running`,
  free GPUs `POST /api/models/unload`. Verified on CT 103 Nov 12 (PoC: upload routing, passthrough,
  both voicing models loaded: 4.4 GB GPU 0, 14.5 GB GPU 1). Model servers inherit llama-swap's
  environment (incl. LLAMA_API_KEY: llama-server then checks the key too). The engine keeps a
  "local" backend (run the programs directly) for single-machine setups.

- **engine**: this Python package. Python only where the AI libraries need it.
- **server**: Rust, axum + tokio, in `server/`. REST API over the runs folder, one GPU job at a time
  (runs `localdub ... --json` with `tokio::process`), live progress to the browser, serves the UI
  and video files. Listens on 127.0.0.1; reached through an SSH tunnel (token auth only if LAN use
  is wanted).
- **web**: React + TypeScript (Vite) in `web/`. Runs list, new run, live progress, both reviews in the
  browser, voice-sample picker (listen and compare), Shorts timeline (AI candidates as markers,
  start/end handles snapped to sentence edges).
- The CLI stays first-class so AI agents can drive localdub too.

## Next steps

1. Engine `--json` (0.6.0): JSON Lines on stdout (`start`, `stage`, `check`, final `result`), human
   messages on stderr; contract in `src/localdub/events.py` and README. Possible later: per-stage
   progress events (lines voiced, images seen) for progress bars; until then the server can show stderr.
2. GPU box (`feat/gpu-box`): `deploy/gpu/` config, Demucs wrapper, service. Ivan's full CT 103 config
   (+ Qwen3.8 presets for Hermes/OpenCode) is `notes/ct103-llama-swap.yaml`. Not deployed until 3.
3. Engine 0.7.0: talks to llama-swap only (router support dropped); `nemo.backend` /
   `demucs.backend` = `http` (default) | `local`. CT 103 switched to llama-swap Nov 12; first full
   run with Shorts worked (8.3 min, Ivan: Shorts "perfect").
4. Server + page (Nov 19–20): runs list (files, what each waits for, worked out from disk), start
   (validated, videos inside the home folder only), uploads (streamed, `<home>/videos`), reviews
   (GET/PUT the waited-for file; *Approve and continue* sets `status: approved`), continue (after
   a review/error, or `shorts --lang` for picked Shorts), make Shorts, job + SSE, /files, the page,
   host + origin guard. Deploy package in `deploy/server/`. Tested for real on CT 103 Nov 20
   (whole run with reviews in the page: Ivan "looking great"). Since then: release builds +
   `deploy/update.sh`; AI panel (engine 0.8.0 `call` events → job.calls; engine stderr → job.log;
   `/api/status` from llama-swap `/running` + `/metrics`, live every 2 s while watched).
   Language-agnostic (Nov 20, engine 0.9.0, plan part A, PRs #18–#22): language table, channels
   choose `--from/--to` (+ speaker), neutral keys and review labels, take check/prompts/voice
   scoring per language, dictionaries per channel, channels + languages in the server and page.
   Voice picker (Nov 20, engine 0.10.0, part B): `localdub voice <run> [--pick]`, voice-candidates.json
   v2 (stable `n`, listed test clones, the current voice too, `picked`), routes …/voice, …/voice/pick,
   …/revoice, `VoicePicker.tsx` (also inside review 1, writing its `voice:` line).
   Downloads (Nov 20, part C): POST /api/downloads runs yt-dlp into `<home>/videos` beside a dub
   (`-f bv+ba/b -S res:1080,vcodec:h264,acodec:aac`: YouTube 403s its single-file format 18;
   title made safe with `--replace-in-metadata`; `--print` lines `[info]`/`[file]` +
   `--progress-template`; checked against real yt-dlp 2026.10.26 + Deno 2.9 in the dev container).
   The CT 103 checkpoint after A+B was postponed by Ivan (Nov 20: "lets not test yet").
   UI mock-up approved Nov 20 (Ivan: "absolutely crazy good! its perfect!"). Data for it (engine
   0.11.0): `progress` events (translate, voice: done/total/line/at), TTS calls labelled by line
   with `audio_seconds`; Job gets started/ended/stage_started ms, timings, progress; RunSummary
   timings; GET …/waveform (#25). The page (`feat/ui-overhaul`): screens Studio / New run / Review /
   Voices / Shorts by `#/…`; reviews edited as structured lines (the file stays the truth, "Edit as
   text" shows it); Shorts cuts moved by whole sentences (the renderer reads `sentences A-B`); fonts
   self-hosted (@fontsource); screenshots: `docs/screenshots/shots.sh` (README images; `OUT=` for checks).
   CT 103 test Nov 22 (13-min English video → German, ~35 min, translation ~20 min): "dub is good
   and the shorts are actually fire". Plan of Nov 22 (approved): Shorts only → models from any server
   per task (`localdub models`, Models screen) → guides (`docs/cli.md`, `localdub guide`, Agent
   Skill). Shorts only (engine 0.12.0): `run --shorts-only` (state `mode: "shorts"`, stages up to
   review 1 then `shorts-original`), channels may lack a dub language until their first dub,
   RunSummary `mode` + `files.original`/`source_video` (served at `/videos/<file>`), the reviews
   switch starts on for a new channel. Models from any server (engine 0.13.0): `localdub models`
   (list; `--server/--url/--kind/--key-stdin/--remove`, `--set TASK=SERVER/MODEL`, `--effort
   USE=LEVEL` incl. `default` = no `reasoning_effort`, `--test TASK` → `models_test` event),
   `check` per task's server, `call` events name their `server`; a server moved to another address
   forgets its saved key. Models screen (`#/models`): routes `/api/models…` (keys only on stdin;
   tests refused while a run is on air, one at a time; children killed when the server stops
   waiting). Guides (engine 0.14.0): `docs/cli.md`, `localdub guide`, `skills/localdub/SKILL.md`.
   Plan of Nov 23 (Ivan): fix one line after the dub (engine 0.15.0: `localdub line`, POST
   …/lines/{id} with the words on stdin, *Fix a line* under the timeline) → Shorts captions timed by
   the take check's words → notifications → OpenRouter preset → Docker image; GitHub issues for the
   backlog.
   **Next**: a CT 103 checkpoint (ask first): update, a Shorts-only run, Models: Try it on all
   five tasks, translation at "low" on the 13-min video (was ~20 min). Token auth only if
   LAN use is wanted (until then: SSH tunnel). CT 103
   is sometimes used for gaming: ask before running things there.
5. App image + docker compose (Nov 23, `feat/docker`); GPU-side services stay on CT 103.
6. Queue (Dec 24, #46, `feat/queue`, written through ork: plan of 8 orders + review fixes, drafted
   and written by merc-deepseek, reviewed by merc-mistral): videos or links with their channels run
   one after another (`/api/queue…`, *Add to the queue*); a run that needs a person steps aside as
   `waiting` and the next starts; continuing goes through `POST /api/queue/<id>/continue` (the page
   does it; a direct continue of a queued run is refused); `<home>/queue.json` survives restarts;
   the queue continues runs with the entry's own `--no-review`/`--shorts N` (the engine doesn't keep
   them). Merged (#67).
7. Notifications on the page (Dec 24, #54, `feat/notifications-page`, written through ork like the queue):
   GET/PUT `/api/notify`, POST `/api/notify/test`; the engine is unchanged. The server writes settings.json
   itself (a lock shared with the Models screen's changes; serde_json `preserve_order` keeps the keys'
   order). The test runs the whole `check --notify`, so it takes several seconds. Ivan tries it before
   the PR is merged.

## Backlog

- Voice: dubbed voice can sound accented ("a bit Indian") in English. Ideas: the speaker-similarity
  choice (built, verify on CT 103), a second TTS engine compared automatically (Qwen3-TTS through
  its own package with the sample's transcript; llama.cpp `/tts` takes audio only), other models.
- Distant/quiet speech is missed: try transcribing the levelled vocals stem; flag "voice but no words".
- Review 1 lists too much on full videos (~12% unknown words); fix one line without approving all
  of review 2; `--fast` mode (translation thinking off).
- Clipped endings inside a word ("vide") still pass the take check.
- Voice candidates: the test clones aren't checked like real takes (TTS sometimes fluffs words); score
  differences ≲ 0.01 are noise with 4 sentences × 1 seed (Nov 12: candidates 0.966 / 0.957 / 0.930,
  Ivan's ref.wav 0.956; ranking matched his ear). The score shortlists, the ear decides close calls.
- Log noise from the speaker model (torch `key_padding_mask` warning, HF Hub token notice).
- Separation uploads `audio44.wav` as WAV (~300 MB for 30 min) and gets two WAVs back; FLAC would
  halve that once localdub and the GPU box are on different machines.
- Shorts selection takes ~2 min per language even on a 3-minute excerpt (~10K tokens at effort "low").
- llama-servers behind llama-swap inherit `LLAMA_API_KEY` and check it again; llama-swap's own
  unauthenticated call after a health check logs `unauthorized: Invalid API Key` (harmless).
- The voice stage didn't get faster with Nemotron kept loaded (108 s → 105 s): the per-round reload
  wasn't the bottleneck; TTS (~30 s per round) and the checks are.
- Server security (Nov 19): POST /runs validates name/channel (safe folder names, no leading `-`)
  and requires `video` to be an existing file; the server listens on 127.0.0.1 unless
  LOCALDUB_LISTEN says otherwise, answers only to its own Host names (DNS-rebinding guard; more via
  LOCALDUB_ALLOWED_HOSTS) and refuses state changes whose Origin is another site or whose
  Sec-Fetch-Site is cross-site (CSRF; the Vite dev proxy rewrites Host and Origin). Videos must be
  inside the home folder. Download links (SSRF guard, Nov 20): one http(s) piece, after `--`; no
  localhost, IP literals in any form, dotless names, .local/.lan/.internal/.home.arpa or userinfo
  (`download::check_url`); and yt-dlp runs with `--use-extractors default,-generic`, so only links
  of sites it knows are fetched (verified: internal links get "No suitable extractor" before any
  request). Before opening it to the LAN: token auth.

<p align="center">
  <img src="web/public/favicon.svg" width="84" alt="">
</p>

<h1 align="center">localdub</h1>

<p align="center">
  <b>Dub your videos into another language, in your own voice.</b><br>
  The same speaker, the original soundtrack, timed to the second. On your own GPUs, no cloud.
</p>

<p align="center">
  <a href="https://github.com/ivanwe2/localdub/actions/workflows/tests.yml"><img src="https://img.shields.io/github/actions/workflow/status/ivanwe2/localdub/tests.yml?branch=main&label=tests&logo=githubactions&logoColor=white&labelColor=16181b" alt="tests"></a>
  <a href="https://github.com/ivanwe2/localdub/actions/workflows/release.yml"><img src="https://img.shields.io/github/actions/workflow/status/ivanwe2/localdub/release.yml?branch=main&label=web%20app%20build&logo=githubactions&logoColor=white&labelColor=16181b" alt="web app build"></a>
  <a href="LICENSE"><img src="https://img.shields.io/github/license/ivanwe2/localdub?labelColor=16181b&color=ffb547" alt="MIT license"></a>
  <img src="https://img.shields.io/badge/runs-local%20by%20default-ff5b2e?labelColor=16181b" alt="runs locally by default">
  <img src="https://img.shields.io/badge/languages-26%20in%20%C2%B7%207%20out-ffb547?labelColor=16181b" alt="26 video languages, 7 dub languages">
  <br>
  <img src="https://img.shields.io/badge/engine-Python%203.10%2B-3776ab?logo=python&logoColor=white&labelColor=16181b" alt="Python 3.10+">
  <img src="https://img.shields.io/badge/server-Rust%20%C2%B7%20axum-dea584?logo=rust&logoColor=white&labelColor=16181b" alt="Rust, axum">
  <img src="https://img.shields.io/badge/page-React%20%C2%B7%20TypeScript-61dafb?logo=react&logoColor=white&labelColor=16181b" alt="React, TypeScript">
  <img src="https://img.shields.io/github/last-commit/ivanwe2/localdub?labelColor=16181b&color=a19c94" alt="last commit">
</p>

<p align="center">
  <img src="docs/images/studio.gif" width="900" alt="The localdub studio while a run is voiced: the video as editing-timeline tracks (the original voice, both texts, the dub filling in line by line, the music), with the stages and clocks above">
</p>

localdub takes a video and gives it back in another language. The speaker's own cloned voice says
the translation, each line where they said the original, over the video's untouched music and
effects. Then it cuts vertical Shorts from the best moments. Out of the box every model runs on your
own machines: no uploads, no per-minute fees, nobody else's servers (and if you want, any task can use
another server, cloud APIs included). On two 16 GB consumer GPUs a 30-minute video takes about 30
minutes.

> [!IMPORTANT]
> **Consent.** Only clone the voice of someone who has agreed to it, and only process videos you
> have the rights to. YouTube lists "cloning one's own voice to create voice overs or dubs" among the
> uses that don't need an AI disclosure label, which covers creators dubbing their own videos.

## Why it sounds like the speaker, not like AI

- **The speaker's voice, not a stock voice.** The voice is cloned from the speaker's own speech in
  the video. A speaker-verification model picks the sample, and then every take, that sounds most
  like them. You can always compare by ear and pick another.
- **The soundtrack stays.** Demucs splits the voice from the music and effects; only the voice is
  replaced, levelled like the original.
- **Timed to the original.** Each sentence gets a length budget from how long the speaker took to say
  it. Lines too long in every take are shortened and voiced again, so the dub never races or drags.
- **Every line is listened to.** Each take is transcribed back by a second model and checked against
  the script: wrong words, clipped endings, takes that don't fit their slot are voiced again with
  another seed.
- **It learns your channel.** Spelling fixes, names, a glossary and every approved line feed the next
  video, so the second video needs fewer fixes than the first.
- **Shorts on the side.** A vision model watches the video, then the strongest 25-60 s stretches are
  proposed: they stand alone, hook early and end on a payoff. Rendered 9:16 with big captions timed
  word by word as they're spoken, in the dub or the original language. Or skip the dub: *Shorts only* turns a video straight into Shorts.
- **Your models, your choice.** Every task (text, vision, voice, hearing, separation) can use any model
  on any server, your GPU box or an OpenAI-compatible API, picked and tried on the Models screen. Or
  one click for frontier models: the *OpenRouter* setup puts text and vision on hosted models (Claude,
  GPT, Gemini…) to compare with your own, and every run shows its text model and what it cost.
- **Yours to automate.** One command-line tool with JSON events and plain exit codes, so a person, a
  script or an AI agent can drive it, with a [guide](docs/cli.md) for people and `localdub guide` plus
  an [Agent Skill](skills/localdub/SKILL.md) for agents. The web app is built on the same commands.

## A look inside

<table>
  <tr>
    <td width="50%"><img src="docs/images/review.png" alt="Review 1: the transcript's doubtful lines with one-click fixes for names and spellings"></td>
    <td width="50%"><img src="docs/images/voices.png" alt="Voices: three samples from the video and the channel's voice, each scored and with four test sentences to play"></td>
  </tr>
  <tr>
    <td><b>Review the transcript.</b> Only the doubtful lines: names, unknown words, the model's fixes, each one click.</td>
    <td><b>Pick the voice.</b> Samples from the video, scored by how much their clones sound like the speaker. Your ear decides close calls.</td>
  </tr>
  <tr>
    <td><img src="docs/images/shorts.png" alt="Shorts: AI-ranked candidates as markers on the whole video, a 9:16 preview with captions, cuts moved a sentence at a time"></td>
    <td><img src="docs/images/new-run.png" alt="New run: upload a video, download one from a link or use one on the box; choose the channel and its languages"></td>
  </tr>
  <tr>
    <td><b>Pick the Shorts.</b> Ranked candidates on a timeline of the whole video, a 9:16 preview, cuts that move a sentence at a time.</td>
    <td><b>Start a run.</b> Upload a video, paste a link, or use one already on the box. One channel per voice and language pair.</td>
  </tr>
  <tr>
    <td><img src="docs/images/models.png" alt="Models: a card per task with its server and model, how hard the text model thinks, Try it, and the servers"></td>
    <td><img src="docs/images/studio-light.png" alt="The studio in light mode, with the AI console's speed meters and the GPUs"></td>
  </tr>
  <tr>
    <td><b>Choose the models.</b> Any model on any server for each task, with what it needs, how hard it thinks, and a <i>Try it</i>.</td>
    <td><b>Watch it work.</b> Tokens per second on LED meters, both GPUs live, every model request listed. Dark or light, following your system.</td>
  </tr>
  <tr>
    <td colspan="2"><img src="docs/images/fix-line.png" alt="Fix a line: the lines worth a listen under the timeline; one open with the original and the dub to play, its words to change and Another take"></td>
  </tr>
  <tr>
    <td colspan="2"><b>Fix one line, not the whole dub.</b> The lines worth a listen (failed checks, lines that run long) under the timeline, or any line from it: hear the original and the dub, change the words or ask for another take. Only that line is voiced again, the dub re-mixed and its Shorts re-rendered, in a minute or two.</td>
  </tr>
  <tr>
    <td colspan="2" align="center"><img src="docs/images/phone.png" width="300" alt="The studio on a phone"><br><b>On a phone, too.</b></td>
  </tr>
</table>

<sub>Screenshots from a made-up demo (`docs/screenshots/`): no real video, speech or voice.</sub>

## How it works

```mermaid
flowchart LR
  video([video]) --> separate[separate<br>Demucs]
  separate --> transcribe[transcribe<br>Nemotron]
  transcribe --> spelling[spelling<br>Gemma + hunspell]
  spelling --> review1{{review 1}}
  review1 --> translate[translate<br>Gemma]
  translate --> review2{{review 2}}
  review2 --> voice[voice<br>Qwen3-TTS, checked by Nemotron]
  voice --> mix[mix<br>ffmpeg]
  mix --> dub([dubbed video + subtitles])
  mix --> shorts([Shorts<br>Gemma vision])
```

| Stage | What happens | Model / tool |
|---|---|---|
| prep | cut an excerpt if asked, extract the audio | ffmpeg |
| separate | split the voice from the music and effects, so the dub can replace the voice and keep the rest | Demucs `htdemucs_ft` |
| transcribe | every word with its time; long videos in parts of up to 25 min, cut at pauses | Nemotron 3.5 Transcribe via NeMo-Speech.cpp |
| spelling | words → sentences by their times; spelling fixes, allowed **only** for words hunspell says are misspelled, so real words are never "corrected" | Gemma 4 31B (llama.cpp) |
| **review 1** | you check the doubtful lines and choose the voice sample | the page, or a text file |
| translate | whole sentences, 20 at a time with context; each gets a length budget from how long the speaker took to say it; the channel's names, glossary and past approved lines are given as examples | Gemma 4 31B |
| **review 2** | you check the translation | the page, or a text file |
| voice | every line in the speaker's cloned voice; each take is transcribed back and checked; takes that fail, don't fit, or sound less like the speaker are replaced by another seed; lines too long in every take are shortened and voiced again | Qwen3-TTS (llama.cpp), Nemotron, WavLM |
| mix | lines placed where the speaker spoke (a line may start up to 1 s late so it never talks over the one before), the voice levelled like the original, laid over the music; video with the dub as the default track and the original as the second; subtitles | ffmpeg, numpy |

The reviews are optional: `--no-review` (or leaving the switch off in the page) runs straight
through and picks the voice by its score.

**Choosing the voice.** A speaker-verification model (WavLM x-vectors) turns a few seconds of speech
into a fingerprint; recordings of the same person point in nearly the same direction, whatever the
language. localdub builds the speaker's voiceprint from their real speech in the video, then
- picks the voice sample: up to three clean stretches are found, a few test sentences are cloned
  from each, and the sample whose clones sound most like the speaker wins;
- picks the takes: each line gets two good takes (passing the check, fitting the slot) and keeps the
  one that sounds more like the speaker.

The score shortlists, the ear decides close calls: `localdub voice RUN` makes the candidates from any
transcribed run, together with test clones of the channel's voice now, so they can be heard side by
side (in the web app: *Voices*); `localdub voice RUN --pick 2` (or `current`, or a stretch like
`01:20-01:38`) makes one the channel's voice, and `localdub run RUN --redo voice` re-dubs a finished
run with it.

**Learning per channel.** Approved reviews teach the channel (`~/dub/channels/NAME/`): spelling
corrections you made or kept are applied next time without asking, unknown words you left are
accepted, names and the glossary go to the translator, and every approved line becomes an example
for future translations (`memory.jsonl`). `--no-review` runs learn nothing.

## Get started

**You need** a GPU machine running [llama-swap](https://github.com/mostlygeek/llama-swap) with the
models localdub uses (Gemma 4 31B text and vision, Qwen3-TTS, Nemotron 3.5 Transcribe, Demucs; see
[deploy/gpu/README.md](deploy/gpu/README.md)), and on the machine where localdub runs: Python ≥ 3.10,
ffmpeg with libass, hunspell, DejaVu Sans. It was built and runs on a Proxmox LXC with 2× RTX 5060 Ti
16 GB.

```
git clone https://github.com/ivanwe2/localdub ~/localdub
VENV=~/venvs/demucs-gpu bash ~/localdub/deploy/install.sh     # also every language's spelling dictionary
localdub check                                                # is everything in place?

localdub run video.mp4 --channel mychannel --from bg --to en  # a new channel: dub it, stopping twice for review
localdub run video2.mp4 --channel mychannel --no-review --shorts 3
                                                              # the next video in one go, plus 3 Shorts per language
```

For the web app on the same machine (as root), then from your laptop through an SSH tunnel:

```
bash ~/localdub/deploy/update.sh                     # engine, yt-dlp and the latest web app build
ssh -N -L 8080:127.0.0.1:8080 root@gpu-box           # laptop, then open http://localhost:8080
```

**Or with Docker**, on any machine with Docker (the models stay on your GPU box, or on OpenRouter):

```
curl -O https://raw.githubusercontent.com/ivanwe2/localdub/main/compose.yaml
echo "LOCALDUB_LLM_URL=http://gpu-box:9876" > .env     # your llama-swap; LLAMA_API_KEY=… if it has a key
docker compose up -d                                  # then open http://localhost:8080
docker compose run --rm localdub localdub check       # is everything in place?
```

The image (`ghcr.io/ivanwe2/localdub`, rebuilt on every change and every week for a fresh yt-dlp) has
the web app and the engine with ffmpeg, every language's spelling dictionary, yt-dlp and the speaker
model on the CPU (`docker build --build-arg SPEAKER=0 .` leaves that out, about 1 GB smaller). Channels,
runs, uploaded videos, `settings.json` and saved keys live in the volume `localdub-data`. It listens on
this machine only, like the systemd service: reach it from elsewhere through an SSH tunnel. Model
servers can also be set later on the *Models* screen (a llama-swap on the Docker host itself is
`http://host.docker.internal:9876`, the default). The same screen turns on phone notifications
(*Notifications on your phone*, below the models); a protected ntfy topic's token goes in `NTFY_TOKEN`,
and your own ntfy server's address in `NTFY_TOKEN_SERVER` (see `compose.yaml`).

**Guides.** The command line step by step, every file you edit and what to do when something goes
wrong: [docs/cli.md](docs/cli.md). For AI agents: `localdub guide` prints the whole loop (commands,
exit codes, the files a run waits on, the events), and [skills/localdub](skills/localdub/SKILL.md) is
an Agent Skill that points them to it (Claude Code: `cp -r skills/localdub ~/.claude/skills/`).

## Commands

```
localdub check [--notify]                        is everything in place? (--notify: send a test notification)
localdub languages                               the languages it knows, and which it can dub into
localdub run VIDEO --channel NAME                dub a whole video
          [--from LANG --to LANG]                a new channel's languages (required the first time)
          [--speaker man|woman]                  optional, for gendered languages (see below)
          [--start 1:00 --duration 2:30]         only an excerpt
          [--name NAME] [--no-review] [--shorts N]
localdub run VIDEO --channel NAME --shorts-only  no dub: the transcript, then Shorts in the video's language
          [--from LANG] [--shorts N]             (a new channel needs only --from; N: render the top N)
localdub run NAME                                continue a run (after a review or an error)
localdub run NAME --redo STAGE                   redo from a stage on
localdub shorts NAME [--lang dub|original] [--auto N] [--redo select|vision]
localdub voice NAME [--pick N|current|MM:SS-MM:SS]
                                                 compare voice samples from a run, pick one
localdub line NAME ID [--text "..."] [--new-take]
                                                 fix one line of a finished dub (show it without options)
localdub channel NAME [--speaker man|woman|none] a channel's settings
localdub models                                  which model does each task, on which server
          [--set TASK=SERVER/MODEL] [--effort USE=LEVEL] [--test TASK]
localdub models --server NAME --url URL [--kind openai] [--key-stdin] [--remove]
                                                 add or change a server (any OpenAI-compatible one)
localdub models --preset openrouter --key-stdin  text and vision on OpenRouter (--preset local: back)
localdub guide                                   the guide for AI agents (docs/cli.md is the one for people)
```

Exit codes: 0 done, 3 waiting for a human, 1 error.

### Languages

A channel dubs from one language into another, set on its first run (`--from bg --to en`) and fixed
after that, because what it learns (spellings, glossary, approved lines) belongs to that pair. The
video can be in any of the 26 languages in `localdub languages`, the European ones Nemotron
transcribes (English, German, French, Italian, Portuguese, Spanish, Russian, Bulgarian, Dutch,
Polish, Ukrainian, Romanian, Czech, Swedish, Turkish, Norwegian, Danish, Finnish, Croatian, Slovak,
Hungarian, Estonian, Greek, Lithuanian, Latvian, Slovenian; Finnish without a spelling check, as
Debian has no hunspell dictionary for it); the dub can be in any the voice model speaks (setting
`tts_languages`: en, de, fr, it, pt, es, ru; Qwen3-TTS also speaks Chinese, Japanese and Korean,
which need their own sentence and caption rules first). For gendered languages (Spanish, Russian,
German…) `--speaker man|woman` lets the translation get first-person forms right ("I was tired");
nothing else uses it.

### The two reviews

A run stops at each review. In the web app you edit it line by line; on the command line it prints
the file to edit: change its first line to `status: approved` and run `localdub run NAME` again.

- **Review 1, the transcript**: only doubtful lines (new automatic fixes, guessed names, unknown
  words). On a channel's first video it lists the candidate voice samples with their "sounds like
  the speaker" scores: keep `voice: auto` (the best), write a number, a stretch (`voice: 01:20-01:38`) or a
  WAV path. Nothing doubtful and a known voice: no stop.
- **Review 2, the translation**: every line with its time slot and character budget, marked with
  the languages' codes (`BG:` the original, `EN:` the dub); an empty dub line stays silent; terms go
  under `glossary:` as `source term = dub term` (e.g. `хлебарки = cockroaches`).

### Shorts

From a finished run: ffmpeg measures shot cuts and movement; Gemma looks at the video (a frame every
4 s, four per image) and rates how interesting each stretch is to watch; then Gemma reads the speech
with what's on screen and proposes 6 candidates of 25-60 s that stand alone, hook early and end on a
payoff, strongest first. Mark the ones you want in `shorts/<lang>/candidates.txt` (or `--auto N`, or
tick them in the page). Each Short is 1080x1920: the full frame over a blurred copy of itself, the
title on top and big burned-in captions, timed by when each word is spoken: `--lang original` cuts
from the original audio with the transcript's word times; the dub's captions use the times the take
check heard each word (takes voiced before 0.16.0 share each line's length by characters).

**Shorts only** (`--shorts-only`, or *Shorts only* in the page): no translation, no voice. The run
separates, transcribes and spell-checks (one review, the transcript, which becomes the captions; or
none with `--no-review`), then proposes Shorts in the video's language. A new channel then needs only
its video language (`--from`); it gets its dub language on its first dub (`--to`, once).

### Models: which one does what, and where

Five tasks use models; each is one model on one server, set with `localdub models` (or the page's
*Models* screen, which also explains what each needs):

| Task | What it does | Needs |
|---|---|---|
| text | spelling fixes, the translation, shortening, choosing Shorts | a chat model (`/v1/chat/completions`) that answers in JSON; big and good in both languages |
| vision | watches the video for Shorts | a chat model that takes images |
| voice | the cloned voice | Qwen3-TTS on llama.cpp's TTS server (`/tts`) |
| hearing | the transcript with word times, and the take check | `/v1/audio/transcriptions` with word timestamps (Nemotron, Whisper) |
| separation | the voice apart from music and effects | `deploy/gpu/demucs_server.py` (`/separate`) |

A server is a URL, a key and a kind: `llama-swap` (the default server `main` is `llm_url`; it reaches
the TTS and Demucs servers through `/upstream/<model>/`) or `openai`, any OpenAI-compatible server
(local ones like LM Studio, vLLM or Ollama, or a cloud API; its TTS or Demucs server is called
directly). Keys come from `--key-stdin` (kept in `~/dub/keys.json`, readable only by you, never
printed) or from a server's `key_env` / `key_file`. A server outside your network gets a warning:
frames, transcripts and voice samples are sent there. `--effort translate=low` makes the translation
think less (several times faster; `medium` is the default, `default` lets the server decide).
`--test voice` tries a task with one small real request.

```
localdub models --server cloud --url https://api.example.com --kind openai --key-stdin < key.txt
localdub models --set text=cloud/some-model --effort translate=default
localdub models --test text
```

**Ready-made: OpenRouter.** One key ([openrouter.ai/keys](https://openrouter.ai/keys)) for hundreds of
hosted models, paid per use. `localdub models --preset openrouter --key-stdin < key.txt` (or *Use
OpenRouter for text and vision* on the Models screen) adds the server `openrouter` and gives it text
(Claude Sonnet 5.5) and vision (Gemini 4 Hydrogen); the voice clone, hearing and separation stay on
your GPUs, as OpenRouter has no such models. The Models screen then suggests models per task with
their prices (from Claude Opus 5.5 for the best translations to DeepSeek V4.1 Flash at about a cent
per video), OpenRouter's reported cost of each request is added up per run, and `--preset local`
puts text and vision back on your own server. The transcript, the translation and frames of the video
go to OpenRouter and the model's provider.

To compare a hosted model with your own: dub the same video again under another name
(`--name video-sonnet`) with the other model on. Each run then shows which text model made it, how
long its stages took and what its requests cost (`cost` and `models` in its `state.json`).

### For scripts, servers and agents: `--json`

Every command takes `--json`. Messages for people stay on stderr; stdout then carries one JSON object
per line, and the last line is always the result:

```
{"event": "start", "command": "run", "run": "market", "channel": "mychannel", "dir": "...", "stages": [...], "done": []}
{"event": "stage", "stage": "separate", "status": "started"}
{"event": "stage", "stage": "separate", "status": "done", "seconds": 19.3}
{"event": "result", "status": "waiting", "exit_code": 3, "run": "market",
 "waiting_for": {"kind": "review1", "file": ".../review-1-transcript.txt"}}
```

`status` is `done`, `waiting` (`waiting_for.kind`: `review1`, `review2` or `shorts`) or `error` (with
`error` and, if a stage failed, `stage`). A finished run's result has `outputs`, `shorts` and `timings`;
`check --json` sends one `check` event per line it checks. Every request to a model also sends a
`call` event (`kind`: `chat`, `tts`, `asr` or `separation`, with the model, seconds, and for chat the
tokens and tokens per second; for voice and transcription the audio's length). The translate and voice
stages send `progress` events line by line (`done`, `total`, and `at`: where that line is in the
video). See `src/localdub/events.py`.

## Requirements

- **A model server: [llama-swap](https://github.com/mostlygeek/llama-swap)** on a GPU machine with
  the models localdub uses: Gemma 4 31B (text and vision) and Qwen3-TTS on llama.cpp, Nemotron 3.5
  Transcribe on `nemo-speech serve`, and Demucs through the small wrapper in `deploy/gpu/`. llama-swap
  starts and stops them as requests need them. See [deploy/gpu/README.md](deploy/gpu/README.md).
- Where localdub runs: Python ≥ 3.10, **ffmpeg** with libass, **hunspell** with the dictionary of each
  channel's video language (`localdub languages --apt de` names the Debian packages; `deploy/install.sh`
  installs every language's, about 85 MB in all, or `LANGS="de fr"` only those plus the channels'; a
  run without its dictionary stops before any GPU work, makes no channel, and says what to install),
  **DejaVu Sans**; for picking the voice by likeness also `transformers` (`.[voice]`, CPU).

Settings: create `~/dub/settings.json` with just the keys that differ from `src/localdub/settings.py`,
e.g. `{"llm_url": "http://gpu-box:9876", "translate_effort": "low"}` (`localdub models` writes its
`servers`, `tasks` and thinking levels there for you). The main server's API key comes from
`$LLAMA_API_KEY` or the `LLAMA_API_KEY=` line of `/etc/llama.env`. To run Nemotron or Demucs on the
same machine as localdub instead of behind the server, set `"nemo": {"backend": "local"}` or
`"demucs": {"backend": "local"}` (paths and devices are in the same sections); localdub then frees
the GPUs before running them.

## The web app

`server/` is a Rust server (axum) that runs `localdub ... --json` for you, one run at a time, and
`web/` is the page it serves. In the page you upload a video, download one from a link (YouTube and
the other sites yt-dlp knows; it lands in the videos folder as `yt-<id>-<title>.mp4`, up to 1080p,
and runs beside a dub; links to other pages or files, and into the machine or the local network, are
refused), or give a path inside the home folder; then start a run and follow it live: the run on air
is shown as editing-timeline tracks (the speaker's voice, both texts, the dub as it is voiced, the
music), with its stages, clocks, the AI's speed on LED meters, and the GPUs. The reviews are edited
line by line (one-click fixes for names and spellings, character budgets, the glossary; or as text),
voices are compared by ear and by score, and Shorts are picked on a timeline of the whole video with
a 9:16 preview, their cuts moved a sentence at a time.

**Get told when it needs you.** A run takes about as long as its video, so you needn't watch it:
the bell in the top bar turns on browser notifications (the page tells you when a run waits for a
review or ends, while its tab is in the background; browsers allow it on http://localhost, so
through the tunnel). For your phone, even with the page closed, the engine can push a message through
[ntfy](https://ntfy.sh): set it on the page (*Models*, then *Notifications on your phone*), or in
`~/dub/settings.json` as `"notify": {"ntfy": "https://ntfy.sh/<a topic only you know>"}` (optionally
`"page_url": "http://localhost:8080"` to open the run from the message; `$NTFY_TOKEN` for a protected
topic: it's sent only to `https://ntfy.sh`, or to your own ntfy server when `$NTFY_TOKEN_SERVER` names it,
whatever the topic's address says), subscribe to the topic in the ntfy app, and
try it with *Send a test* on the page or `localdub check --notify`. It's sent after `run`, `shorts`,
`voice` and `line` when they ran at least a minute (`notify.min_seconds`). An ntfy.sh topic is readable
by anyone who knows its name, and a message holds the run's name (and an error's first line): pick an
unguessable topic or run your own.

To put it on a Linux machine (no Rust or Node needed there): CI builds the package (one static
server binary plus the page) on every merge to `main` that changes it, and publishes it on the
GitHub release [`app`](https://github.com/ivanwe2/localdub/releases/tag/app). With the repo cloned to
`~/localdub` (see Get started), `bash ~/localdub/deploy/update.sh` updates the engine and installs or
updates the web app as a systemd service. It listens on that machine only, hence the SSH tunnel. It
won't restart the service while a run or a download is going (`--force` does). To build the package
yourself: `bash deploy/server/build.sh` in the dev container makes `dist/localdub-app.tar.gz`; unpack
it on the machine and run its `install.sh`.

To run it from source on the machine where localdub runs, so both see the same files:

```
cd web && npm ci && npm run build && cd ..          # the page, into web/dist
cd server && cargo build --release && cd ..
server/target/release/localdub-server               # http://127.0.0.1:8080
```

| Setting | Default | |
|---|---|---|
| `LOCALDUB_HOME` | `~/dub` | channels and runs, the same folder the engine uses |
| `LOCALDUB_ENGINE` | `localdub` | the engine's command |
| `LOCALDUB_LISTEN` | `127.0.0.1:8080` | there is no login yet: open it to the network (`0.0.0.0:8080`) only on a trusted LAN |
| `LOCALDUB_ALLOWED_HOSTS` | | other names the browser uses to reach it, e.g. `192.168.0.71:8080` |
| `LOCALDUB_WEB` | `web/dist` | the built page |
| `LOCALDUB_MODELS_URL` | `http://127.0.0.1:9876` | llama-swap, for the models' and GPUs' status (`none`: no status); its key from `LLAMA_API_KEY` |
| `LOCALDUB_YTDLP` | `yt-dlp` | yt-dlp's command, for downloads from links (`none`: no downloads) |

For downloads from links, `update.sh` (and the package's `install.sh`) installs
[yt-dlp](https://github.com/yt-dlp/yt-dlp) and [Deno](https://deno.com) (the JavaScript runtime yt-dlp
needs for YouTube) into `/usr/local/bin`, checked against their published checksums, and updates
yt-dlp on every run: sites change and an old yt-dlp stops working. Extra yt-dlp options (cookies, a
proxy) can go into `/etc/yt-dlp.conf`. Download only videos you have the rights to dub.

The API:

| | |
|---|---|
| `GET /api/runs` | every run: its stages, files, and what it waits for (a review, picking Shorts) |
| `POST /api/runs` | start one: `video`, `channel`, `name`, optional `no_review`, `shorts`, `shorts_only`; for a new channel also `source` and `target` (language codes; Shorts only: `source` alone) and optionally `speaker` (`man`/`woman`) |
| `GET /api/channels` | every channel: the languages it dubs from and into, its speaker, whether it has a voice |
| `GET /api/languages` | the languages localdub knows (`localdub languages`): which can be dubbed into, which dictionaries are installed |
| `GET` / `PUT /api/models` | the servers, the model doing each task and what each needs, the thinking levels (`localdub models`); change them: `{"tasks": {"text": {"server": "main", "model": "…"}}, "efforts": {"translate": "low"}}` |
| `PUT` / `DELETE /api/models/servers/<name>` | add or change a server: `{"url", "kind", "key"}` (the key goes to the engine on stdin and never comes back); remove one no task uses |
| `POST /api/models/presets/<name>` | a ready-made setup: `openrouter` with `{"key": "…"}` (on stdin), or `local` |
| `POST /api/models/test`, `GET /api/models/test/voice.wav` | try a task with one small real request: `{"task": "voice"}` (not while a run is on air); the voice test's clip |
| `GET` / `PUT /api/runs/<run>/review` | the file the run waits for: read it, save it (plain text) |
| `POST /api/runs/<run>/continue` | go on after a review or an error, or render the picked Shorts |
| `POST /api/runs/<run>/shorts` | propose Shorts for a finished run: `{"lang": "dub"}` or `"original"` |
| `POST` / `GET /api/runs/<run>/voice` | make voice samples from the run's speech (with test clones, and of the channel's voice now); read them |
| `POST /api/runs/<run>/voice/pick` | make one the channel's voice: `{"pick": 2}` or `{"pick": "current"}` |
| `POST /api/runs/<run>/revoice` | dub a finished run again with the channel's voice |
| `POST /api/runs/<run>/lines/<id>` | fix one line of a finished dub: `{"text": "…"}` and/or `{"new_take": true}` (the words go to the engine on stdin) |
| `GET /api/runs/<run>/waveform` | how loud the speaker's voice and the music are along the video (600 steps, 0–100), for the timeline |
| `GET /api/videos`, `PUT /api/videos/<file>` | the uploaded and downloaded videos; upload one (the body is the file) |
| `POST /api/downloads` | download a video from a link with yt-dlp: `{"url": "https://…"}` (one at a time, beside a run) |
| `GET /api/download`, `GET /api/download/events` | the current download (title, which part, bytes, speed, time left; the video when done; `queue_entry`: the queue entry that started it, or null), and live |
| `GET /api/queue`, `GET /api/queue/events` | the queue in run order (`next_id`, `entries`), and live as Server-Sent Events |
| `POST /api/queue` | add a video or a link to the queue: `video` or `url`, `channel`, `name`, optional `no_review`, `shorts`, `shorts_only`, `source`, `target`, `speaker` (201 with the entry; 409 a name already used, 503 a link without yt-dlp) |
| `PUT /api/queue/order` | reorder the queue: `{"ids": ["q2", "q1"]}`, every entry's id once |
| `DELETE /api/queue/<id>` | take an entry out (not while it is running or downloading); its run stays |
| `POST /api/queue/<id>/continue` | go on with an entry that waits for a person or failed: back to `queued` |
| `GET /api/job`, `GET /api/job/events` | the current run (with its latest model requests and log, start and stage times, stage timings, line-by-line progress), and live as Server-Sent Events |
| `GET /api/status`, `GET /api/status/events` | the models llama-swap has running and each GPU's load, memory, temperature and power, live every 2 s |
| `GET /api/notify` | the ntfy topic and the page's address from `settings.json` (`""` for one not set) |
| `PUT /api/notify` | set them: `{"ntfy": "https://ntfy.sh/my-topic", "page_url": "http://localhost:8080"}` (an empty `ntfy` turns notifications off; 422 with the reason for a wrong address) |
| `POST /api/notify/test` | send a test message through the engine (`localdub check --notify`): `{"ok": true, "detail": ""}`, or `ok` false with why not |
| `GET /files/<run>/<path>` | a run's files |
| `GET /videos/<file>` | an uploaded or downloaded video (the page previews a Shorts-only run's original with it) |

One run at a time on the GPUs. The queue runs several one after another: each entry is `queued`,
`downloading`, `running`, `waiting`, `done` or `failed`; a run that needs a review steps aside as
`waiting` until you continue it. `no_review` skips the reviews, but a Shorts-only entry with no
number of Shorts still stops as `waiting` for its Shorts pick; give it `shorts: N` with N above 0
(the default, `shorts: 0`, still stops for the pick) to go straight through. The queue is the file `~/dub/queue.json` and survives a restart. The server only answers to
its own host names and takes changes only from its own page (not from other sites open in the same
browser).

## Development

```
pip install -e ".[dev]"
python -m pytest -q -m "not slow"     # unit tests, seconds
python -m pytest -q                   # plus two whole runs against fake model servers, ~2 min
cd server && cargo test               # the server, against fake engine and yt-dlp scripts
cd web && npm test                    # the page's helpers and components
cd web && npm run dev                 # the page with instant reload, using the server on :8080
sh docs/screenshots/shots.sh          # the README's screenshots, from a made-up demo (dev container)
```

The end-to-end tests run the real pipeline against stand-ins (`tests/fakes/`): a fake llama-swap
(chat, vision, TTS, transcription; separation goes on to the real `deploy/gpu/demucs_server.py`
running a fake Demucs), plus a fake `nemo-speech` for the local backend, on a generated video with
made-up Bulgarian sentences. One run uses the server for everything, the other the local backends.
They need ffmpeg, hunspell with the Bulgarian dictionary (`hunspell-bg`) and DejaVu fonts, nothing else.

## License

[MIT](LICENSE)

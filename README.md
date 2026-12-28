<img src="docs/images/icon.png" width="96" alt="Hex EU+ app icon">

# Hex EU+

<a href="https://opencode.ai"><picture><source media="(prefers-color-scheme: dark)" srcset="https://opencode.ai/brand/badges/opencode-built-with-g-dark-20.svg"><img alt="Built with OpenCode" src="https://opencode.ai/brand/badges/opencode-built-with-g-light-20.svg" height="20" /></picture></a>

Hex EU+ is local voice dictation and meeting transcription for the Mac. Hold a
key, speak, and it pastes. It is a fork of [Hex](https://github.com/anomalyco/hex),
changed so that using it at work in the EU is easier to defend under the GDPR.

## What's different from Hex

- **Only your voice until everyone agrees.** A meeting starts with just your
  microphone. The other participants are added after you confirm that everyone
  agreed, and *Someone objects* removes them again.
- **Notices to copy.** One for the calendar invitation and one for the call's
  chat, plus a consent record in every transcript.
- **No meeting audio is kept.** The recording is deleted once the final
  transcript is written.
- **Meetings expire.** After 7, 30, 90, 180 or 365 days (90 by default) they are
  deleted for good, including their exported Markdown.
- **Seven speech models,** all of them running on your computer.
- **No update checks,** and no features that send your content to a hosted model
  on their own. Annotate and Meeting radar are gone.

[**EU-PRIVACY.md**](EU-PRIVACY.md) explains each change, why it helps, and where
it stops helping. It is not legal advice, and it does not make any particular
recording lawful.

## How it works

- hold the shortcut, speak, then let go
- Hex EU+ transcribes on your device and pastes into whatever app you're in
- the first run downloads a speech model; transcription then runs without the
  internet
- experimental features live in Labs, at the bottom of the sidebar

## What it does

- hold the shortcut to dictate, or set Shortcut mode to Tap to start and stop
  with a press
- Option-Shift-V pastes the last dictation again
- History keeps your dictations, searchable, for 7 days by default
- Statistics shows how much you dictate
- Output runs every dictation through steps you choose (word replacements,
  built-in cleanups, your own scripts, an optional OpenCode rewrite), with
  different steps per app or website
- Vocabulary is one list of names Hex EU+ should know; Qwen3-ASR reads it while
  transcribing, Parakeet models read it with Labs › Vocabulary help on, and the
  OpenCode rewrite uses it
- Meetings records a call and writes the transcript (off by default)
- an authenticated local API and the [TypeScript SDK](sdk/typescript/README.md)
  transcribe with the same model, for your own tools

The OpenCode rewrite, meeting notes written by OpenCode, and your own scripts are
off until you turn them on. They can send text to whatever service you point them
at.

Output and History:

<img src="docs/images/output.png" width="600" alt="Hex EU+ output: the steps every dictation runs, a Try box, and different steps per app">

<img src="docs/images/history.png" width="600" alt="Hex EU+ history: past dictations, a search field, and one entry's raw transcript, app, processing and model">

## Speech models

Hex EU+ downloads one model the first time it runs. On an English system that's
Parakeet Unified English; other languages start with the model recommended for
them. The same model serves dictation, meetings and `hex transcribe`.

| Model | Languages | Download | Good to know |
| --- | --- | --- | --- |
| Parakeet Unified English | English | 731 MB | writes while you talk |
| Parakeet v3 | 25 European | 739 MB | hears which language you speak |
| Orukeet | 25 European | 739 MB | hears which language you speak |
| Fluid Speech Pro | 25 European | 741 MB | hears which language you speak |
| Qwen3-ASR 0.6B | 30, including Chinese | 850 MB | reads your vocabulary |
| Cohere Transcribe 2 | 14 | 2.4 GB | the largest download |
| Cohere Transcribe 2 Nano | 14 | 527 MB | the smallest download |

Add a GGUF model of your own with "Add model file…" in the picker.

## Install

There are no ready-made downloads of Hex EU+. The DMG, Homebrew and other
installers for Hex give you the original app, without the changes above.

Build it on an Apple silicon Mac with macOS 15 or later. You need Xcode 26,
CMake and [Rust](https://rustup.rs):

```sh
git clone https://github.com/arnoulR/hex-eu-plus.git
cd hex-eu-plus
HEX_LOCAL_BUILD=1 HEX_RELEASE_UNSIGNED=1 ./scripts/build-app.sh
```

The app is then at `target/app/Hex EU+.app`; drag it to Applications. This build
has no developer signature, so macOS asks for the Microphone and Accessibility
permissions again after every rebuild. Signing it with your own certificate
avoids that.

Hex EU+ keeps its settings, history and meetings apart from Hex, so both can be
installed. It never updates itself: to update, pull and build again.

The Windows and Linux code is still here, but Hex EU+ is not packaged or tested
there. See [`docs/windows.md`](docs/windows.md) and
[`docs/linux.md`](docs/linux.md) for source builds.

## Command line

`hex transcribe meeting.m4a` prints a recording's transcript, whether or not
the app is running. It reads WAV, AIFF, CAF, FLAC, MP3, AAC, Ogg, WebM, MKV, and
MP4/M4A/MOV, including a video's soundtrack. The same `hex` controls the
running app (`hex status`, `hex dictation`, `hex settings`); see
[`docs/cli.md`](docs/cli.md).

The command is inside the app. Link it somewhere on your `PATH` that you own:

```sh
ln -s "/Applications/Hex EU+.app/Contents/MacOS/hex" ~/.local/bin/hex
```

## MCP server

Hex EU+ includes a built-in local Model Context Protocol (MCP) server. `hex mcp`
speaks MCP over stdio and serves the meetings Hex EU+ recorded on this machine,
read-only. It runs against its local data without launching the app, needs no
API key, and sends no audio or text anywhere. Its tools are:

- `list_meetings`: recorded meetings, newest first
- `search_transcripts`: stemmed, fuzzy, BM25-ranked search over transcripts and notes
- `get_transcript`: a meeting as You/Them turns, optionally one time range or speaker
- `get_meeting_notes`: the stored title and summary, when there is one
- `get_chapters`: the topics a meeting moved through, when it has chapters

Each meeting is also a `hex-meeting://<meeting_id>` resource holding its
metadata, notes, and transcript as Markdown. Point an MCP client at it:

```json
{
  "mcpServers": {
    "hex": { "command": "hex", "args": ["mcp"] }
  }
}
```

The tools share their queries with `hex meetings`; see
[`docs/transcript-cli.md`](docs/transcript-cli.md).

More docs are in [`docs/`](docs/README.md). Most are written for the original Hex,
so some describe features or downloads that Hex EU+ doesn't have.

## Feedback and contributing

Found a bug or have an idea? [Open an issue](https://github.com/arnoulR/hex-eu-plus/issues/new/choose),
in English or German. Pull requests are welcome; start with
[CONTRIBUTING.md](CONTRIBUTING.md). Report security problems privately, as
[SECURITY.md](SECURITY.md) describes.

## Credits

Hex EU+ is built on [Hex](https://github.com/anomalyco/hex) by its authors and
contributors. They don't maintain this fork, so please don't report Hex EU+
problems to them.

MIT licensed; see [LICENSE](LICENSE).

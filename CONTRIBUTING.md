# Contributing

Bug reports, ideas and pull requests are welcome, in English or German.

- **Bugs and ideas:** [open an issue](https://github.com/arnoulR/hex-eu-plus/issues/new/choose).
  Leave out private dictations, transcripts, audio and full logs.
- **Security problems:** report them privately, as [SECURITY.md](SECURITY.md)
  describes.
- **Problems that also exist in the original Hex:** say so in the issue. Please
  don't report Hex EU+ problems to the Hex project.

## What fits

Hex EU+ is for macOS, and it exists to make dictation and meeting transcription
easier to defend under EU data protection law. Changes that keep more data, send
content off the computer, or weaken the consent steps don't fit, even as an
option. For anything large, open an issue first so you don't build something
that won't be merged.

## Build and check

You need an Apple silicon Mac with macOS 15 or later, Xcode 26, CMake and
[Rust](https://rustup.rs).

```sh
./scripts/setup.sh
scripts/check            # formatting, clippy, code shape and tests
scripts/check meeting    # the same formatting check, then only matching tests
```

Install [cargo-nextest](https://nexte.st) first, so a test that hangs is stopped
and named. To run the app, follow
[Install](README.md#install) in the README.

[AGENTS.md](AGENTS.md) explains how the code is laid out and the rules it keeps.
If a change alters what a window shows, its reference images in `tests/golden/`
change too; [docs/design-system.md](docs/design-system.md) says how to update
them.

## Pull requests

1. Branch from `dev` and open the pull request against `dev` in this repository,
   not in `anomalyco/hex`.
2. Say what changes for the person using the app, and how you tested it.
3. If you change how meetings, retention or network access work, update
   [EU-PRIVACY.md](EU-PRIVACY.md) in the same pull request.

Contributions are licensed under the [MIT License](LICENSE), like the rest of
the project.

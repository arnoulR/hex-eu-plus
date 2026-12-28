# Project Documentation

Start with the document for your task.

## User & Platform Guides

- [`../README.md`](../README.md): install and use Hex EU+ on macOS, Windows, and Linux.
- [`../EU-PRIVACY.md`](../EU-PRIVACY.md): what the Hex EU+ fork changes for EU data protection (meeting consent, retention, no audio, model catalog).
- [`windows.md`](windows.md): Windows x64 and ARM64 requirements, installation, and source builds.
- [`linux.md`](linux.md): Linux X11 and Wayland requirements, portals, and installation.
- [`nix.md`](nix.md): Nix flake packaging, development shell, and Home Manager autostart.
- [`transforms.md`](transforms.md): TypeScript transformation API (`~/.config/hex/hex.config.ts`).
- [`admin.md`](admin.md): macOS managed-preference feature locks (`anomaly.hex`).
- [`../ios/README.md`](../ios/README.md) & [`../android/README.md`](../android/README.md): build and test Hex Mobile on iOS and Android.
- [`../sdk/typescript/README.md`](../sdk/typescript/README.md): public `@kitlangton/hex` TypeScript transcription SDK.

## Engineering Reference & Contracts

- [`../AGENTS.md`](../AGENTS.md): workflow, repo layout, cross-cutting invariants, and verification commands.
- [`../CONTRIBUTING.md`](../CONTRIBUTING.md) & [`../SECURITY.md`](../SECURITY.md): how to contribute, and how to report a vulnerability.
- [`design-system.md`](design-system.md): Rune + `rune-kit` + OpenCode theme tokens, shared UI pieces, copy rules, and `--snap` scenes.
- [`cli.md`](cli.md): `hex` control CLI and `POST /control` protocol contract.
- [`transcript-cli.md`](transcript-cli.md): read-only `hex history` and `hex meetings` JSON contracts.
- [`streams.md`](streams.md): live `/streams` pushed-audio transcription contract.
- [`opencode-compatibility.md`](opencode-compatibility.md): OpenCode loopback service discovery (including Windows WSL) and HTTP generation contract.
- [`specs/local-transcription-service.md`](specs/local-transcription-service.md): embedded local transcription service protocol and host lifecycle guarantees.
- [`specs/hex-words.md`](specs/hex-words.md): cross-platform `.hexwords` v1 vocabulary and word-replacement file spec.
- [`perf.md`](perf.md): strobe benchmark harness and isolated desktop benchmark cases.
- [`downloads.md`](downloads.md): `src/net` TLS, proxy resolution, resumable downloads, and public download URLs.
- [`plans/release-service.md`](plans/release-service.md): Anomaly release service target names, `install.json` receipt, and updater client rules.

## Releases

`releases/` contains upstream Hex's versioned release notes. Keep them as historical records.

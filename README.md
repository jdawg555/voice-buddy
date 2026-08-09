# Voice Buddy

Open-source desktop dictation. Hold a hotkey, speak, and the words paste into
whatever app you were already using.

Built on [Handy](https://github.com/cjpais/Handy) (MIT). See [NOTICE.md](NOTICE.md).

## What it does

1. Hold **Option** (macOS) while you talk, or tap **Option+Space** to toggle.
2. Speech is transcribed on your machine (Parakeet / Whisper models).
3. Text is pasted into the focused app (Cmd+V by default).
4. Optional on-device cleanup via Apple Intelligence on supported Macs.

No account. No cloud transcription required.

## Requirements

- Rust stable
- [Bun](https://bun.sh)
- Tauri 2 CLI (`bunx tauri`)
- macOS: Accessibility + Microphone permissions

## Develop

```bash
bun install
bunx tauri dev
```

## Build (unsigned)

```bash
bun install
bunx tauri build --bundles app
```

The app lands under `src-tauri/target/release/bundle/macos/`.

### macOS Gatekeeper

Builds from GitHub Releases are **unsigned**. On first open: right-click the
app → Open → Open. Or remove the quarantine flag:

```bash
xattr -cr "/Applications/Voice Buddy.app"
```

## License

MIT. Handy copyright remains with CJ Pais; Voice Buddy changes are Julian Pratt.
See [LICENSE](LICENSE).

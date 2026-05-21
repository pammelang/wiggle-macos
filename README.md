# Wiggle

Lightweight macOS menu-bar app that simulates dev activity in Terminal.app. Every 10 seconds it jiggles the mouse, types a random dev-prompt phrase, and backspaces it. Auto-pauses when Terminal isn't frontmost so it never leaks keystrokes into your real work.

## Tray menu

- **Start** — opens Terminal.app and begins the wiggle loop.
- **Continue** — resumes after an auto-pause (e.g., you switched apps).
- **Stop** — fully halts the loop.
- **Quit** — exits.

Tray title indicator: `●` running, `⏸` paused, blank when stopped.

## Download

Prebuilt macOS app: [releases/Wiggle-macos.zip](releases/Wiggle-macos.zip) — unzip and drag `Wiggle.app` to `/Applications`.

## Prerequisites

1. Install Rust:
   ```sh
   curl --proto '=https' --tlsv1.2 -sSf https://sh.rustup.rs | sh
   source "$HOME/.cargo/env"
   ```
2. Install the Tauri v2 CLI:
   ```sh
   cargo install tauri-cli --version "^2.0" --locked
   ```

## Run (dev)

```sh
cd src-tauri
cargo tauri dev
```

A tray icon appears in the menu bar. No Dock icon, no window.

## Build (release)

```sh
cd src-tauri
cargo tauri build
```

Bundle is written to `src-tauri/target/release/bundle/macos/Wiggle.app`.

## macOS permissions

On first run the app will request:

1. **Accessibility** — required for synthetic keystrokes/mouse events. Grant it under **System Settings → Privacy & Security → Accessibility**, then restart the app.
2. **Automation (System Events)** — required for the focus check (`osascript`). Grant it the first time it's prompted.

## Notes

- Focus check polls once per tick (10s), so a max ~10s drift exists between switching focus and the loop noticing.
- The phrase pool lives in `src-tauri/src/prompts.rs` — edit and rebuild to change it.
- Tick interval is `TICK_SECONDS` in `src-tauri/src/wiggle.rs`.

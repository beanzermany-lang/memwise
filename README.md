<div align="center">

<img src="assets/icon.png" width="96" alt="memwise icon">

# memwise

**See what's eating your memory, in plain language.**<br>
A free and open-source activity monitor for macOS, Windows and Linux that groups processes by app and tells you what each one is.

[![Download for macOS](https://img.shields.io/badge/Download-macOS-1f2329?style=for-the-badge&logo=apple&logoColor=white)](../../releases/latest)
[![Download for Windows](https://img.shields.io/badge/Download-Windows-1f2329?style=for-the-badge&logo=windows&logoColor=white)](../../releases/latest)
[![Download for Linux](https://img.shields.io/badge/Download-Linux-1f2329?style=for-the-badge&logo=linux&logoColor=white)](../../releases/latest)

[![CI](https://github.com/beanzermany-lang/memwise/actions/workflows/ci.yml/badge.svg)](https://github.com/beanzermany-lang/memwise/actions/workflows/ci.yml)
[![License: MIT](https://img.shields.io/badge/license-MIT-blue.svg)](LICENSE)

<img src="docs/media/demo.gif" width="860" alt="memwise showing Google Chrome's 41 processes as one app, explaining it, and quitting it">

</div>

## Why

Activity Monitor and Task Manager show hundreds of rows like `Google Chrome Helper (Renderer)`, `svchost.exe` and `mds_stores`. memwise answers the questions you actually have:

- **Which app is using my memory?** Forty Chrome helpers become one tile: *Google Chrome, 4.3 GB*.
- **What is this thing?** *Spotlight indexing: builds the search index, busy after updates, then it settles down.*
- **Why is my computer slow right now?** *Memory is almost full. Google Chrome uses 27% of it. Close tabs, or turn on Memory Saver.*
- **Can I quit it safely?** memwise asks the app to quit like its own Quit menu, so it can save your work, and never offers to touch the operating system.

## Features

- **Live treemap by app**, sized by memory or processor use. Every tile is one app, and the small tiles inside are its processes.
- **Smart grouping.** On macOS, an app's helpers join its `.app` bundle. On Windows and Linux, child processes running the same program join their parent, and WebView2 or WebKit helpers count toward the app that started them.
- **Plain-language explanations** for common apps and system processes, written by the community in [`processes.toml`](src-tauri/data/processes.toml).
- **"Why it might be slow"**: almost-full memory, swap, the biggest app you can act on, processor hogs, and temporary background work like indexing.
- **Polite quit.** No force-kill. Apps can still ask you to save.
- **Memory in your tray or menu bar**, updated every few seconds.
- Light and dark themes, and keyboard shortcuts: <kbd>M</kbd> memory, <kbd>C</kbd> processor, <kbd>Space</kbd> pause.

| Overview | One app, explained | Processor |
| --- | --- | --- |
| <img src="docs/media/overview.png" alt="Treemap of apps by memory with findings"> | <img src="docs/media/detail-dark.png" alt="Google Chrome selected, with description, tip and processes"> | <img src="docs/media/processor.png" alt="Treemap sized by processor use"> |

## Safe by design

memwise only reads, until you ask it to quit an app. Even then:

- **It never force-kills.**
  - macOS: AppleScript `quit`, the same as the app's own Quit menu. The app name is passed as an argument and never pasted into a script.
  - Windows: `taskkill` without `/F`, which asks the app's windows to close.
  - Linux and command-line programs: `SIGTERM`.
- **A hard list in Rust** ([`guard.rs`](src-tauri/src/guard.rs)) refuses the operating system (`kernel_task`, `WindowServer`, `svchost`, `explorer`, `systemd`, your desktop shell, …), other users' processes, programs in system folders, memwise itself and the app you started memwise from.
- **The data file can only add caution.** `processes.toml` can mark something `never`, but it can't unlock anything the guard refuses.
- **No mix-ups.** Right before quitting, memwise checks that the process ID still belongs to the same process, by its start time, so a reused PID can't be hit by mistake.
- **No network, no telemetry.**

## How memory is counted

memwise adds up each process's *resident memory* (RSS, or the working set on Windows). Processes of the same app can share some memory, so an app's total is an upper bound. Activity Monitor and Task Manager use slightly different measures by default, so expect small differences. Sizes use binary units, so a 16 GB machine shows 16 GB.

## Install

Download the installer for your system from the [latest release](../../releases/latest).

| System | File |
| --- | --- |
| macOS (Apple Silicon) | `memwise_*_aarch64.dmg` |
| macOS (Intel) | `memwise_*_x64.dmg` |
| Windows 10/11 | `memwise_*_x64-setup.exe` or `.msi` |
| Linux | `.AppImage`, `.deb` or `.rpm` |

> **macOS:** builds are not notarized yet. If macOS says the app is damaged, run `xattr -cr /Applications/memwise.app` once. The first time you quit an app from memwise, macOS asks whether memwise may control it (System Settings → Privacy & Security → Automation).
>
> **Windows:** SmartScreen may warn about an unknown publisher. Choose *More info → Run anyway*.

## Build from source

You need [Rust](https://rustup.rs) 1.95+, Node.js 20+ and the [Tauri prerequisites](https://v2.tauri.app/start/prerequisites/) for your OS.

```sh
git clone https://github.com/beanzermany-lang/memwise.git
cd memwise
npm install
npm run tauri dev       # run the app
npm run tauri build     # build an installer for your OS
```

```sh
npm run dev                              # UI only, in a browser, with sample data
cd src-tauri && cargo test               # grouping, knowledge, guard, quit end to end
cd src-tauri && cargo run --example snapshot   # print the apps memwise sees
```

How it works:

- Rust reads processes with [`sysinfo`](https://crates.io/crates/sysinfo) and groups them in [`group.rs`](src-tauri/src/group.rs).
- [`knowledge.rs`](src-tauri/src/knowledge.rs) adds names and explanations.
- [`insights.rs`](src-tauri/src/insights.rs) writes the findings.
- The Svelte UI draws the treemap on a canvas.

More in [`docs/`](docs).

## Explain a process

The fastest way to help is to explain a process you recognise. Add it to [`src-tauri/data/processes.toml`](src-tauri/data/processes.toml):

```toml
[[process]]
match = ["Spotify", "spotify"]      # macOS bundle name, executable name (no .exe)
category = "media"                  # browser, dev, chat, media, work, background, app, system
description = "Music streaming. It also caches songs and artwork."
quit = "safe"                       # safe, careful, never
tip = "Lower the cache size in Spotify's Storage settings."   # optional
```

Run `cargo test knowledge` and open a pull request. See [CONTRIBUTING.md](CONTRIBUTING.md).

## Roadmap

- Memory history per app for the last hour
- Alerts like "Chrome has used over 8 GB for 10 minutes"
- Per-tab memory for Chromium browsers
- Energy and GPU use
- Force quit for frozen apps, behind an extra confirmation
- Translations

## Also by us

[**diskwise**](https://github.com/beanzermany-lang/diskwise) shows what fills your disk as a treemap and cleans caches safely.

## License

[MIT](LICENSE) © memwise contributors

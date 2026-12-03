# memwise — MVP plan

## Architecture

```
┌──────────────────────────── Svelte (webview) ─────────────────────────────┐
│  Overview: memory/CPU bar · live treemap by app · "why is it slow?"       │
│  Side panel: what this app is, its processes, Quit…                       │
│                 src/lib/api.ts  (Tauri invoke / browser demo)             │
└───────────────────────────────┬───────────────────────────────────────────┘
                       invoke (polled every 2 s)
┌───────────────────────────────┴──────── Rust (src-tauri/src) ─────────────┐
│ monitor.rs    one long-lived sysinfo::System, refreshed per snapshot      │
│ group.rs      processes → apps (macOS .app bundle, same-binary parents,   │
│               helper hosts like WebView2 attributed to their parent)      │
│ knowledge.rs  data/processes.toml: plain-language names, categories,      │
│               descriptions and quit policy (community-editable)           │
│ insights.rs   "why is it slow?": memory pressure, swap, CPU hogs, …       │
│ guard.rs      hard denylist: which processes may never be quit            │
│ control.rs    graceful quit only (AppleScript quit / WM_CLOSE / SIGTERM)  │
│ commands.rs   thin Tauri layer                                            │
└────────────────────────────────────────────────────────────────────────────┘
```

Key ideas

- **Apps, not processes.** Forty `Google Chrome Helper (Renderer)` processes
  are one tile: "Google Chrome, 6.2 GB".
- **Plain language.** Every known process has a one-line explanation and a
  quit policy (`safe`, `careful`, `never`) in `data/processes.toml`.
- **Quitting is polite.** memwise asks an app to quit the way its own Quit
  menu would, so it can offer to save work. It never force-kills.
- **Hard limits live in Rust.** `guard.rs` refuses system processes, other
  users' processes, memwise itself and anything marked `never`, whatever the
  UI or the data file says.

## Milestones

| # | Scope |
|---|-------|
| 1 | Skeleton from diskwise: Tauri 2 + SvelteKit + TS, CI, MIT |
| 2 | Process snapshot + grouping by app, tests |
| 3 | `processes.toml` knowledge base + insights |
| 4 | Guard + graceful quit, tests |
| 5 | UI: live treemap, details, quit dialog, insights, browser demo |
| 6 | Icon, tray with memory usage, real-app check |
| 7 | README, CONTRIBUTING, SECURITY, release workflow, publish script |
| 8 | Final verification and packaging |

# Decisions

1. **Same stack and design system as diskwise** (Tauri 2, Rust, Svelte 5,
   canvas treemap, IBM Plex Sans, CVD-checked palette) so the two apps feel
   like one family and share fixes.
2. **sysinfo 0.40** for processes and memory on all three OSes, with only the
   `system`, `user` and `multithread` features.
3. **Polling, not streaming.** The UI asks for a snapshot every 2 s. One
   long-lived `System` keeps CPU deltas meaningful between calls.
4. **Memory = resident set size (RSS)**, summed per app. Shared pages are
   counted once per process, so app totals are an upper bound. The UI says
   "about" and the README explains it.
5. **Grouping rules, in order:** (1) macOS: the outermost `.app` bundle in the
   executable path; (2) helper hosts (WebView2, crashpad handlers, …) belong to
   their parent's app; (3) a child running the same binary as its parent
   belongs to the parent; (4) otherwise the executable itself.
6. **Graceful quit only.** macOS: `osascript` "tell application id … to quit"
   (the app may ask to save; macOS asks once for Automation permission).
   Windows: `taskkill /PID` without `/F` (sends WM_CLOSE). Linux: SIGTERM.
   No force-kill in v0.1.
7. **PID reuse protection.** A quit request carries the PID *and* its start
   time; the guard refuses if they no longer match.
8. **Knowledge is data**, guard is code: `processes.toml` can mark a process
   `never`, but it can't allow quitting anything the Rust denylist refuses.
9. **Apple's own apps are ordinary apps.** Music, Photos, Terminal and Safari
   (inside its cryptex) live under `/System/…/Applications/`; they're not
   treated as system folders.
10. **Guard order:** itself → core system list → started memwise → other user
    → system folder → policy. The core list is checked before "started
    memwise" so `launchd` is reported as system, not as memwise's parent.

# Contributing to memwise

Thanks for helping! The easiest and most useful contribution is **explaining a process**. You don't need to know Rust or Svelte.

## Explaining a process

1. Find the app in memwise and note its name. Hover a tile, or look at the process list in the side panel.
2. Add a block to [`src-tauri/data/processes.toml`](src-tauri/data/processes.toml):

   ```toml
   [[process]]
   match = ["Notion", "notion"]   # macOS bundle name and/or executable name, without .exe
   category = "work"              # browser | dev | chat | media | work | background | app | system
   description = "Notes and documents. Large workspaces keep more pages in memory."
   quit = "safe"                  # safe | careful | never
   tip = "Close pages you're not using."   # optional
   os = ["macos", "windows"]      # optional, default all
   ```

3. Run `cd src-tauri && cargo test knowledge`.
4. Open a pull request.

### Fields

| Field | Notes |
| --- | --- |
| `match` | Case-insensitive. A trailing version is ignored (`python3.13` matches `python`). The same name can't appear in two entries for the same OS. |
| `name` | Optional. Only when the program's own name is cryptic (`WINWORD` → *Microsoft Word*). |
| `description` | One or two plain sentences, under 220 characters: what it is and why it uses memory. Use no jargon a non-developer wouldn't know. |
| `quit` | `safe`: a normal app. `careful`: quitting also stops something else (syncing, containers, a build). `never`: part of the operating system. |
| `tip` | Optional, under 200 characters. Shown when this app is the reason the computer is slow. Give one concrete action. |

### Rules the tests enforce

- `system` entries can't be `safe` to quit.
- Match names have no `.exe` and don't duplicate another entry.
- The data file can only make memwise *more* careful. Hard limits live in [`guard.rs`](src-tauri/src/guard.rs).

## Working on the code

```sh
npm install
npm run tauri dev                     # the app
npm run dev                           # UI only, in a browser, with sample data
npm run check && npm run format:check
cd src-tauri
cargo fmt && cargo clippy --all-targets -- -D warnings && cargo test
cargo run --example snapshot          # what memwise sees on your machine
```

- Grouping rules live in `group.rs` and are pure functions. Add a test for the OS you're fixing; the tests run on every OS.
- Anything that quits a process goes through `Guard::check_live` and `control::quit`. Never add a force-kill path.
- Commits follow [Conventional Commits](https://www.conventionalcommits.org).
- Changes to `guard.rs` or `control.rs` need a test that shows the new behaviour, plus a maintainer review.

## Reporting bugs

Use the issue templates. If memwise offered to quit something it should never touch, follow [SECURITY.md](SECURITY.md) instead of opening a public issue.

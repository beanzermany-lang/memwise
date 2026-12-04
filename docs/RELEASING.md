# Releasing

One command does everything, in Git Bash (Windows) or a terminal:

```sh
./scripts/release.sh 0.1.1   # bump the version everywhere, commit, push, tag, build, wait
./scripts/release.sh         # rebuild the current version from main (after a fix)
```

The script:

1. checks `gh` login and that `main` is clean, then pulls
2. with a version: updates `package.json`, `package-lock.json`,
   `src-tauri/tauri.conf.json`, `src-tauri/Cargo.toml` and `src-tauri/Cargo.lock`,
   commits and pushes
3. if that version was already released: asks, then deletes the old release and tag
4. tags `main` and pushes the tag, which starts the Release workflow
5. re-runs CI on `main`
6. waits for the installers and prints the download link, or the error lines

The Release workflow refuses a tag that doesn't match the app version, so a
forgotten version bump can't publish the wrong numbers.

#!/usr/bin/env bash
# Build and publish a release in one go.
#
#   ./scripts/release.sh          rebuild the current version from main
#   ./scripts/release.sh 0.1.1    bump to 0.1.1, commit, push, then release
#
# Steps: check gh login and a clean, up-to-date main → (bump the version in
# package.json, package-lock.json, src-tauri/tauri.conf.json, Cargo.toml and
# Cargo.lock) → delete an existing release + tag with that version, after
# asking → tag main → push the tag (starts the Release workflow) → re-run CI
# → wait for the installers and print the result.
set -euo pipefail
cd "$(dirname "$0")/.."

say() { printf '\n\033[1m%s\033[0m\n' "$*"; }
die() { printf '\n\033[31m%s\033[0m\n' "$*" >&2; exit 1; }

command -v gh >/dev/null || die "Install the GitHub CLI first: https://cli.github.com"
command -v node >/dev/null || die "Node.js is needed (the app's build already uses it)."
gh auth status >/dev/null 2>&1 || die "Run 'gh auth login' first."
[ "$(git rev-parse --abbrev-ref HEAD)" = "main" ] || die "Switch to main first: git checkout main"
[ -z "$(git status --porcelain)" ] || die "Commit or stash your local changes first."

say "Updating main"
git pull --ff-only origin main

REPO="$(gh repo view --json nameWithOwner -q .nameWithOwner)"
version_of() { node -p "require('./src-tauri/tauri.conf.json').version"; }
BUMPED=0

if [ $# -ge 1 ]; then
  NEW="${1#v}"
  [[ "$NEW" =~ ^[0-9]+\.[0-9]+\.[0-9]+$ ]] || die "The version must look like 1.2.3"
  OLD="$(version_of)"
  [ "$NEW" != "$OLD" ] || die "The app is already at $NEW. Run without a version to rebuild it."
  say "Bumping $OLD → $NEW"
  npm version "$NEW" --no-git-tag-version >/dev/null
  NEW="$NEW" node - <<'JS'
const fs = require("fs");
const v = process.env.NEW;
const edit = (file, re, to) => {
  const s = fs.readFileSync(file, "utf8");
  if (!re.test(s)) throw new Error(`no version found in ${file}`);
  fs.writeFileSync(file, s.replace(re, to));
};
edit("src-tauri/tauri.conf.json", /"version": "[^"]+"/, `"version": "${v}"`);
edit("src-tauri/Cargo.toml", /^version = "[^"]+"/m, `version = "${v}"`);
const crate = /^name = "([^"]+)"/m.exec(fs.readFileSync("src-tauri/Cargo.toml", "utf8"))[1];
edit("src-tauri/Cargo.lock", new RegExp(`(name = "${crate}"\\r?\\nversion = )"[^"]+"`), `$1"${v}"`);
JS
  git commit -q -am "chore: release v$NEW"
  git push -q origin main
  BUMPED=1
fi

V="$(version_of)"
TAG="v$V"
PKG_V="$(node -p "require('./package.json').version")"
CARGO_V="$(sed -n 's/^version = "\(.*\)"/\1/p' src-tauri/Cargo.toml | head -n 1)"
if [ "$PKG_V" != "$V" ] || [ "$CARGO_V" != "$V" ]; then
  die "Versions differ: package.json $PKG_V, tauri.conf.json $V, Cargo.toml $CARGO_V. Bump all of them with ./scripts/release.sh <next version>."
fi

say "Releasing $TAG of $REPO from $(git rev-parse --short HEAD)"
if gh release view "$TAG" >/dev/null 2>&1 || git ls-remote --exit-code --tags origin "refs/tags/$TAG" >/dev/null 2>&1; then
  printf 'This deletes the existing GitHub release %s (its download files) and its tag,\nthen builds them again from the current main. Continue? [y/N] ' "$TAG"
  read -r ok
  case "$ok" in y | Y | yes) ;; *) die "Stopped. Nothing was changed." ;; esac
  gh release delete "$TAG" --yes --cleanup-tag >/dev/null 2>&1 || true
  git push -q origin ":refs/tags/$TAG" 2>/dev/null || true
fi

before=" $(gh run list --workflow release.yml --limit 30 --json databaseId -q '.[].databaseId' 2>/dev/null | tr '\n' ' ') "
git tag -d "$TAG" >/dev/null 2>&1 || true
git tag -a "$TAG" -m "${REPO#*/} $TAG"
git push -q origin "$TAG"

if [ "$BUMPED" = 0 ]; then
  say "Re-running CI on main"
  gh workflow run ci.yml --ref main >/dev/null 2>&1 || echo "Couldn't start CI by hand; it runs on the next push."
fi

say "Waiting for the release build to start"
RUN=""
for _ in $(seq 1 45); do
  for id in $(gh run list --workflow release.yml --limit 10 --json databaseId,headBranch \
    -q ".[] | select(.headBranch == \"$TAG\") | .databaseId" 2>/dev/null); do
    case "$before" in *" $id "*) ;; *) RUN="$id" && break ;; esac
  done
  [ -n "$RUN" ] && break
  sleep 4
done
[ -n "$RUN" ] || die "The release build didn't start. Look at https://github.com/$REPO/actions"

say "Building installers for macOS, Windows and Linux (about 15–20 minutes)"
echo "You can close this window: the build keeps running on GitHub."
echo "https://github.com/$REPO/actions/runs/$RUN"
if gh run watch "$RUN" --exit-status --interval 30 >/dev/null; then
  say "Done. Downloads: https://github.com/$REPO/releases/tag/$TAG"
else
  echo
  echo "The release build failed. The last error lines:"
  gh run view "$RUN" --log-failed 2>/dev/null | tail -n 60 || true
  die "Send these lines to Claude, or open https://github.com/$REPO/actions/runs/$RUN"
fi

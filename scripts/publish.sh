#!/usr/bin/env bash
# One-time launch script: creates the GitHub repo, pushes the history,
# sets topics/labels, opens starter issues and tags v0.1.0 so the release
# workflow builds the installers.
#
# Usage:  ./scripts/publish.sh [repo-name]     (default: memwise)
# Needs:  git, gh (logged in: `gh auth login`)
set -euo pipefail

REPO="${1:-memwise}"
VERSION="v0.1.0"
cd "$(dirname "$0")/.."

say() { printf '\n\033[1m%s\033[0m\n' "$*"; }

gh auth status >/dev/null 2>&1 || { echo "Run 'gh auth login' first."; exit 1; }
OWNER="$(gh api user -q .login)"
FULL="$OWNER/$REPO"

if [ -n "$(git status --porcelain)" ]; then
  echo "Commit or stash your local changes first."; exit 1
fi

say "1/6  Point README links at $FULL"
if grep -q "OWNER/memwise" README.md; then
  sed -i.bak "s#OWNER/memwise#$FULL#g" README.md && rm README.md.bak
  git add README.md
  git commit -q -m "docs: point README links at $FULL"
fi

say "2/6  Create the public repository and push"
if git remote get-url origin >/dev/null 2>&1; then
  echo "origin already set, pushing"
  git push -u origin main
else
  gh repo create "$FULL" --public --source=. --remote=origin --push \
    --description "See what's eating your memory, in plain language. Open-source activity monitor for macOS, Windows and Linux"
fi

say "3/6  Topics, Issues, Discussions, private vulnerability reports"
gh repo edit "$FULL" --enable-issues --enable-discussions \
  --add-topic activity-monitor --add-topic task-manager --add-topic memory --add-topic ram \
  --add-topic system-monitor --add-topic process-monitor --add-topic tauri --add-topic rust \
  --add-topic svelte --add-topic treemap --add-topic open-source
gh api -X PUT "repos/$FULL/private-vulnerability-reporting" >/dev/null 2>&1 || true

say "4/6  Labels"
gh label create "bug"              --repo "$FULL" --color d73a4a --description "Something isn't working" --force
gh label create "enhancement"      --repo "$FULL" --color a2eeef --description "New feature or request" --force
gh label create "good first issue" --repo "$FULL" --color 7057ff --description "Good for newcomers" --force
gh label create "process info"     --repo "$FULL" --color 0e8a16 --description "Explain a process in processes.toml" --force

say "5/6  Starter issues"
issue() { gh issue create --repo "$FULL" --title "$1" --label "$2" --body "$3" >/dev/null && echo "  + $1"; }

issue "Explain common Windows 11 background processes" "good first issue,process info" \
"Many Windows 11 processes still show up without an explanation, for example \`PhoneExperienceHost\`, \`Widgets\`, \`WidgetService\`, \`SearchApp\`, \`MicrosoftEdgeUpdate\`, \`OneDrive.Sync.Service\` and \`NVIDIA Share\`.

Pick one or more and add entries to \`src-tauri/data/processes.toml\` (plain language, one or two sentences, a quit policy). Run \`cargo test knowledge\`. See CONTRIBUTING.md → *Explaining a process*."

issue "Explain KDE and GNOME desktop processes" "good first issue,process info" \
"On Linux desktops, processes such as \`kded6\`, \`ksmserver\`, \`kactivitymanagerd\`, \`gsd-*\`, \`evolution-*\`, \`gvfsd*\` and \`xdg-desktop-portal*\` have no explanation yet.

Add entries to \`src-tauri/data/processes.toml\` with \`os = [\"linux\"]\`. Most of them should be \`category = \"system\"\` and \`quit = \"never\"\`."

issue "Arrow keys in the \"Most memory\" list" "good first issue,enhancement" \
"The side list is the keyboard path to the treemap. Up and Down should move between rows and Enter should open the app, as in a native list.

Code: \`src/routes/+page.svelte\` (the \`.list\` section). Try it with \`npm run dev\`, which runs in the browser with sample data."

issue "Windows: show product names from the executable's version info" "enhancement" \
"On Windows, unknown apps show their executable name (\`ms-teams\`, \`Code\`). The file's version resource has a friendly *FileDescription* or *ProductName* we could show instead.

Ideas: read it once per executable path and cache it in \`group.rs\` or \`knowledge.rs\`; keep \`processes.toml\` names first. Needs a Windows-only test."

issue "Memory history for the selected app" "enhancement" \
"Show a small chart of the selected app's memory over the last 10 minutes in the side panel, so you can tell whether it keeps growing.

The UI already polls every 2 s, so a ring buffer per app key in \`src/routes/+page.svelte\` is enough for a first version."

say "6/6  Tag $VERSION (starts the release build)"
if ! git rev-parse "$VERSION" >/dev/null 2>&1; then
  git tag -a "$VERSION" -m "memwise $VERSION"
fi
git push origin "$VERSION"

cat <<EOM

Done.
  Repo:     https://github.com/$FULL
  Actions:  https://github.com/$FULL/actions   (installers take about 15 minutes)
  Release:  https://github.com/$FULL/releases/tag/$VERSION

Follow the build with:  gh run watch --repo $FULL
If a job fails:         gh run view --repo $FULL --log-failed
EOM

#!/usr/bin/env bash
# Install the version-controlled git hooks from .git-hooks/ into .git/hooks/.
#
# Run once after cloning:  scripts/install-hooks.sh
#
# Works with both regular clones and git worktrees (where .git is a file
# rather than a directory).

set -euo pipefail

SCRIPT_DIR="$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)"
REPO_DIR="$(dirname "$SCRIPT_DIR")"
HOOK_SRC="$REPO_DIR/.git-hooks"

# Derive the hooks directory from git itself so the script works in
# worktrees (where .git is a file, not a directory) and other non-standard
# setups (e.g. $GIT_DIR env var, bare repos used with worktrees).
HOOK_DST="$(git -C "$REPO_DIR" rev-parse --git-path hooks)"
# git rev-parse --git-path may return a relative path (e.g. .git/hooks in a
# regular clone).  Make it absolute so mkdir/cp work regardless of CWD.
[[ "$HOOK_DST" = /* ]] || HOOK_DST="$REPO_DIR/$HOOK_DST"

# Ensure the hooks directory exists (may be absent in a fresh worktree or if
# hooks were manually removed).
mkdir -p "$HOOK_DST"

# nullglob: if .git-hooks/ is empty the glob expands to nothing instead of
# the literal string "$HOOK_SRC/*", preventing a spurious error.
shopt -s nullglob

for src in "$HOOK_SRC"/*; do
  hook="$(basename "$src")"
  dst="$HOOK_DST/$hook"
  cp "$src" "$dst"
  chmod +x "$dst"
  echo "Installed $hook"
done

echo "Git hooks installed."

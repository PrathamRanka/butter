#!/usr/bin/env bash
set -euo pipefail

ROOT="$(git rev-parse --show-toplevel 2>/dev/null)" || {
    echo "error: run this script from inside the Butter Git repository." >&2
    exit 1
}
cd "$ROOT"

command -v git >/dev/null 2>&1 || { echo "error: Git is required." >&2; exit 1; }
command -v rustfmt >/dev/null 2>&1 || {
    echo "error: rustfmt is required. Install it with: rustup component add rustfmt" >&2
    exit 1
}
command -v npx >/dev/null 2>&1 || {
    echo "error: Node.js/npm is required for Prettier. Install Node.js first." >&2
    exit 1
}

chmod +x .githooks/post-commit
git config core.hooksPath .githooks
echo "Butter post-commit formatter installed."
echo "After each commit, committed Rust/Markdown/JSON/YAML files are checked and formatted."
echo "Formatting changes are recorded in a separate follow-up commit."

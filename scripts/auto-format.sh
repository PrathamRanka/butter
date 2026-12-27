#!/usr/bin/env bash
set -euo pipefail

# Run inside GitHub Actions after checkout. Format the complete repository so
# formatting is consistent regardless of which files the push changed.
cargo fmt --all
npx --yes prettier@3.5.3 --write "**/*.{md,json,yml,yaml}"

git config user.name "github-actions[bot]"
git config user.email "41898282+github-actions[bot]@users.noreply.github.com"

git add -u
if git diff --cached --quiet; then
    echo "No formatting changes needed."
    exit 0
fi

git commit -m "style: auto-format"
git push origin "HEAD:${GITHUB_HEAD_REF:-${GITHUB_REF_NAME}}"

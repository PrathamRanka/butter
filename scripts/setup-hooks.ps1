$ErrorActionPreference = "Stop"

$repoRoot = git rev-parse --show-toplevel
if (-not $repoRoot) {
    throw "Run this script from inside the Butter Git repository."
}
Set-Location $repoRoot

if (-not (Get-Command rustfmt -ErrorAction SilentlyContinue)) {
    throw "rustfmt is missing. Install it with: rustup component add rustfmt"
}
if (-not (Get-Command npx -ErrorAction SilentlyContinue)) {
    throw "Node.js/npm is required for Prettier. Install Node.js first."
}
if (-not (Get-Command bash -ErrorAction SilentlyContinue)) {
    throw "Git Bash is required to run the post-commit hook on Windows."
}

bash -lc "chmod +x .githooks/post-commit"
if ($LASTEXITCODE -ne 0) {
    throw "Could not mark the post-commit hook as executable."
}

git config core.hooksPath .githooks
if ($LASTEXITCODE -ne 0) {
    throw "Could not configure Git hooks."
}

Write-Host "Butter post-commit formatter installed." -ForegroundColor Green
Write-Host "After each commit, committed Rust/Markdown/JSON/YAML files are checked and formatted."
Write-Host "Formatting changes are recorded in a separate follow-up commit."

$ErrorActionPreference = "Stop"

$repoRoot = git rev-parse --show-toplevel
if (-not $repoRoot) {
    throw "Run this script from inside the Butter Git repository."
}

Set-Location $repoRoot

if (-not (Get-Command git -ErrorAction SilentlyContinue)) {
    throw "Git is required."
}
if (-not (Get-Command rustfmt -ErrorAction SilentlyContinue)) {
    throw "rustfmt is missing. Install it with: rustup component add rustfmt"
}
if (-not (Get-Command npx -ErrorAction SilentlyContinue)) {
    throw "Node.js/npm is required for Prettier. Install Node.js first."
}

git config core.hooksPath .githooks
if ($LASTEXITCODE -ne 0) {
    throw "Could not configure Git hooks."
}

Write-Host "Butter pre-commit formatting hook installed." -ForegroundColor Green
Write-Host "Rust files: rustfmt | Markdown/JSON/YAML: Prettier 3.5.3"
Write-Host "The hook runs automatically before every git commit."

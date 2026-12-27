$ErrorActionPreference = "Stop"

$repoRoot = git rev-parse --show-toplevel
if (-not $repoRoot) {
    throw "Run this script from inside the Butter Git repository."
}
Set-Location $repoRoot

cargo fmt --all
if ($LASTEXITCODE -ne 0) {
    throw "rustfmt failed."
}

npx --yes prettier@3.5.3 --write "**/*.{md,json,yml,yaml}"
if ($LASTEXITCODE -ne 0) {
    throw "Prettier failed."
}

Write-Host "All supported project files have been formatted." -ForegroundColor Green

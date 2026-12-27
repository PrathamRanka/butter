$ErrorActionPreference = "Stop"

param(
    [Parameter(Mandatory = $true)]
    [string]$InstallerPath
)

$installer = (Resolve-Path $InstallerPath).Path
$testRoot = Join-Path $env:TEMP ("butter-installer-test-" + [guid]::NewGuid())
$installDir = Join-Path $testRoot "installed"

try {
    New-Item -ItemType Directory -Path $testRoot | Out-Null

    $install = Start-Process -FilePath $installer -ArgumentList @(
        "/VERYSILENT", "/SUPPRESSMSGBOXES", "/NORESTART", "/DIR=$installDir"
    ) -Wait -PassThru
    if ($install.ExitCode -ne 0) {
        throw "Installer exited with code $($install.ExitCode)."
    }

    $app = Join-Path $installDir "butter-app.exe"
    $uninstaller = Join-Path $installDir "unins000.exe"
    if (-not (Test-Path $app -PathType Leaf)) {
        throw "Installed application executable was not found."
    }
    if (-not (Test-Path $uninstaller -PathType Leaf)) {
        throw "Uninstaller was not created."
    }

    $uninstall = Start-Process -FilePath $uninstaller -ArgumentList @(
        "/VERYSILENT", "/SUPPRESSMSGBOXES", "/NORESTART"
    ) -Wait -PassThru
    if ($uninstall.ExitCode -ne 0) {
        throw "Uninstaller exited with code $($uninstall.ExitCode)."
    }

    if (Test-Path $installDir) {
        throw "Uninstall left the application install directory behind."
    }

    Write-Host "Installer smoke test passed: install, executable presence, and clean uninstall."
}
finally {
    if (Test-Path $testRoot) {
        Remove-Item -LiteralPath $testRoot -Recurse -Force
    }
}

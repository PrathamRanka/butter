# Installing Butter

Butter is currently distributed as a Windows x64 installer built with Inno Setup.

## Build locally

From the repository root, build the release executable and compile the installer:

```powershell
cargo build --release -p butter-app
iscc installer/Butter.iss
```

The installer is written to `dist/Butter-Setup-0.1.0-x64.exe`.

## Install and uninstall

Run the installer and follow the setup wizard. The desktop shortcut is optional. The Start Menu shortcut is created by default.

To uninstall, open **Settings → Apps → Installed apps**, find **Butter**, and select **Uninstall**. The installer removes the application directory and its shortcuts.

User preferences in `%APPDATA%/Butter/preferences.json` are intentionally preserved during uninstall so a reinstall does not silently discard a user's dock order and position.

## Automated packaging validation

The **Windows installer** GitHub Actions workflow builds the release executable, compiles the installer, installs it into an isolated temporary directory, checks the executable and uninstaller, runs the uninstaller silently, and verifies that the installation directory is removed.

This automated smoke test does not replace testing the interactive setup wizard on a Windows 11 desktop.

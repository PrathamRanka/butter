#[cfg(windows)]
mod app_discovery;

#[cfg(windows)]
mod windows_app;

#[cfg(windows)]
fn main() -> windows::core::Result<()> {
    windows_app::run()
}

#[cfg(not(windows))]
fn main() {
    eprintln!("Butter's native desktop application currently requires Windows 11.");
}

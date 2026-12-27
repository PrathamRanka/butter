//! Windows Start Menu shortcut discovery.
//!
//! Discovery is intentionally read-only: Butter never edits Start Menu entries.

use std::{
    fs,
    path::{Path, PathBuf},
};

/// A launchable shortcut discovered in a Start Menu Programs directory.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct AppShortcut {
    pub name: String,
    pub path: PathBuf,
}

/// Produces a compact, Unicode-safe label for a dock button.
#[must_use]
pub fn button_label(name: &str) -> String {
    let mut chars = name.chars();
    let label: String = chars.by_ref().take(10).collect();
    if chars.next().is_some() {
        format!("{label}…")
    } else {
        label
    }
}

/// Finds shortcuts in the current-user and all-users Start Menu folders.
pub fn discover_start_menu_apps() -> Vec<AppShortcut> {
    let roots = [
        std::env::var_os("APPDATA")
            .map(|value| PathBuf::from(value).join("Microsoft/Windows/Start Menu/Programs")),
        std::env::var_os("PROGRAMDATA")
            .map(|value| PathBuf::from(value).join("Microsoft/Windows/Start Menu/Programs")),
    ];

    discover_from_roots(roots.into_iter().flatten())
}

/// Discovers shortcut files from the supplied roots, recursively.
///
/// Results are sorted, de-duplicated by display name, and capped to keep the dock compact.
pub fn discover_from_roots(roots: impl IntoIterator<Item = PathBuf>) -> Vec<AppShortcut> {
    let mut shortcuts = Vec::new();

    for root in roots {
        collect_shortcuts(&root, &mut shortcuts);
    }

    shortcuts.sort_by_key(|app| app.name.to_lowercase());
    shortcuts.dedup_by(|left, right| left.name.eq_ignore_ascii_case(&right.name));
    shortcuts.truncate(7);
    shortcuts
}

fn collect_shortcuts(directory: &Path, output: &mut Vec<AppShortcut>) {
    let Ok(entries) = fs::read_dir(directory) else {
        return;
    };

    for entry in entries.flatten() {
        let path = entry.path();
        let Ok(file_type) = entry.file_type() else {
            continue;
        };

        if file_type.is_dir() {
            collect_shortcuts(&path, output);
            continue;
        }

        if !file_type.is_file()
            || !path
                .extension()
                .is_some_and(|extension| extension.eq_ignore_ascii_case("lnk"))
        {
            continue;
        }

        let Some(name) = path.file_stem().and_then(|stem| stem.to_str()) else {
            continue;
        };

        let name = name.trim();
        if !name.is_empty() {
            output.push(AppShortcut {
                name: name.to_owned(),
                path,
            });
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::{fs, time::SystemTime};

    struct TestDirectory(PathBuf);

    impl TestDirectory {
        fn new() -> Self {
            let nonce = SystemTime::now()
                .duration_since(SystemTime::UNIX_EPOCH)
                .expect("system clock should be after Unix epoch")
                .as_nanos();
            let path = std::env::temp_dir().join(format!(
                "butter-app-discovery-{}-{nonce}",
                std::process::id()
            ));
            fs::create_dir_all(&path).expect("test directory should be created");
            Self(path)
        }

        fn path(&self) -> &Path {
            &self.0
        }
    }

    impl Drop for TestDirectory {
        fn drop(&mut self) {
            let _ = fs::remove_dir_all(&self.0);
        }
    }

    #[test]
    fn button_label_keeps_short_names_unchanged() {
        assert_eq!(button_label("Terminal"), "Terminal");
    }

    #[test]
    fn button_label_truncates_by_unicode_characters() {
        assert_eq!(button_label("abcdefghijk"), "abcdefghij…");
        assert_eq!(
            button_label("🦀🦀🦀🦀🦀🦀🦀🦀🦀🦀🦀"),
            "🦀🦀🦀🦀🦀🦀🦀🦀🦀🦀…"
        );
    }

    #[test]
    fn discovers_shortcuts_recursively_and_ignores_other_files() {
        let directory = TestDirectory::new();
        let nested = directory.path().join("Utilities");
        fs::create_dir_all(&nested).unwrap();
        fs::write(directory.path().join("Editor.lnk"), []).unwrap();
        fs::write(nested.join("Terminal.LNK"), []).unwrap();
        fs::write(directory.path().join("notes.txt"), []).unwrap();

        let apps = discover_from_roots([directory.path().to_path_buf()]);

        assert_eq!(apps.len(), 2);
        assert_eq!(apps[0].name, "Editor");
        assert_eq!(apps[1].name, "Terminal");
    }

    #[test]
    fn ignores_missing_roots() {
        let missing = std::env::temp_dir().join("butter-no-such-start-menu-folder");
        assert!(discover_from_roots([missing]).is_empty());
    }

    #[test]
    fn de_duplicates_names_case_insensitively() {
        let directory = TestDirectory::new();
        let nested = directory.path().join("Utilities");
        fs::create_dir_all(&nested).unwrap();
        fs::write(directory.path().join("Browser.lnk"), []).unwrap();
        fs::write(nested.join("browser.lnk"), []).unwrap();

        let apps = discover_from_roots([directory.path().to_path_buf()]);

        assert_eq!(apps.len(), 1);
    }

    #[test]
    fn caps_the_dock_to_seven_shortcuts() {
        let directory = TestDirectory::new();
        for index in 0..10 {
            fs::write(directory.path().join(format!("App{index}.lnk")), []).unwrap();
        }

        let apps = discover_from_roots([directory.path().to_path_buf()]);

        assert_eq!(apps.len(), 7);
    }
}

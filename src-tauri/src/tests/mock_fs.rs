///
/// Mock filesystem tests for config.rs path detection.
///
/// Creates a fake home directory tree that mirrors what macOS and Linux
/// look like, then runs the path-detection logic against it and verifies
/// every expected path is found.

use std::fs;
use std::path::{Path, PathBuf};

// ── Helpers ───────────────────────────────────────────────────────────────────

/// Create a directory and all parents, panic on failure.
fn mkdir(root: &Path, rel: &str) -> PathBuf {
    let p = root.join(rel);
    fs::create_dir_all(&p).unwrap_or_else(|e| panic!("mkdir {:?}: {}", p, e));
    p
}

/// Collect only paths that exist under `root`, given a list of relative
/// substrings. Returns (expected_found, missing).
fn check_paths<'a>(root: &Path, expected: &[&'a str]) -> (Vec<PathBuf>, Vec<&'a str>) {
    let mut found = vec![];
    let mut missing = vec![];
    for rel in expected {
        let p = root.join(rel);
        if p.exists() {
            found.push(p);
        } else {
            missing.push(*rel);
        }
    }
    (found, missing)
}

// ── Shared home-dir dotfiles (same on all platforms) ─────────────────────────

const HOME_DOTFILES: &[&str] = &[
    ".kiro",
    ".kiro-shared",
    ".orca",
    "orca",
    ".claude",
    ".cursor",
    ".copilot",
    ".codex",
    ".gemini",
    ".continue",
    ".roo",
    ".aider-desk",
    ".augment",
    ".codeium",
    ".tabnine",
    ".qwen",
    ".ollama",
    ".openhands",
    ".grok",
    ".grokbot",
    ".lingma",
    ".trae",
    ".agents",
    ".vibe",
    ".forge",
    ".rovodev",
    ".aside",
];

fn create_home_dotfiles(home: &Path) {
    for dir in HOME_DOTFILES {
        mkdir(home, dir);
    }
}

// ── macOS mock filesystem ─────────────────────────────────────────────────────

fn create_macos_home(home: &Path) {
    create_home_dotfiles(home);

    // ~/Library/Application Support
    let app_support = home.join("Library").join("Application Support");
    for rel in &[
        "Code/User/workspaceStorage",
        "Code/User/globalStorage",
        "Cursor/User/workspaceStorage",
        "Cursor/User/globalStorage",
        "Claude",
        "Windsurf/User/workspaceStorage",
        "claude-cli",
        "com.anthropic.claude",
        "com.openai.chat",
        "GitHub Copilot",
        "ollama",
        "Tabnine",
        "continue",
        "Codeium",
        "cursor",
    ] {
        mkdir(&app_support, rel);
    }

    // ~/Library/Logs
    let logs = home.join("Library").join("Logs");
    for rel in &["Code", "Cursor", "Claude"] {
        mkdir(&logs, rel);
    }

    // ~/Library/Caches
    let caches = home.join("Library").join("Caches");
    for rel in &["com.anthropic.claude", "com.todesktop.cursor", "Ollama"] {
        mkdir(&caches, rel);
    }

    // ~/Desktop and ~/Documents for workspace detection
    mkdir(home, "Desktop");
    mkdir(home, "Documents");
    mkdir(home, "Projects");
}

// ── Linux mock filesystem ─────────────────────────────────────────────────────

fn create_linux_home(home: &Path) {
    create_home_dotfiles(home);

    // ~/.config (XDG_CONFIG_HOME)
    let config = home.join(".config");
    for rel in &[
        "Code/User/workspaceStorage",
        "Code/User/globalStorage",
        "cursor/User/workspaceStorage",
        "cursor/User/globalStorage",
        "Claude",
        "windsurf/User/workspaceStorage",
        "github-copilot",
        "ollama",
        "tabnine",
        "continue",
        "codeium",
    ] {
        mkdir(&config, rel);
    }

    // ~/.local/share (XDG_DATA_HOME)
    let local_share = home.join(".local").join("share");
    for rel in &["code/logs", "cursor/logs", "ollama"] {
        mkdir(&local_share, rel);
    }

    // ~/Desktop etc.
    mkdir(home, "Desktop");
    mkdir(home, "Documents");
    mkdir(home, "projects");
}

// ── Path-detection logic (extracted from config.rs, platform-agnostic) ───────
//
// We re-implement the detection logic here using a passed-in `home` root
// instead of calling dirs::home_dir(), so we can point it at our mock trees.

fn detect_home_dotfiles(home: &Path) -> Vec<PathBuf> {
    let candidates = crate::config::HOME_DOTFILE_CANDIDATES;
    candidates
        .iter()
        .filter_map(|(rel, _label)| {
            let p = home.join(rel);
            if p.exists() { Some(p) } else { None }
        })
        .collect()
}

fn detect_macos_app_data(home: &Path) -> Vec<PathBuf> {
    let app_support = home.join("Library").join("Application Support");
    let logs        = home.join("Library").join("Logs");
    let caches      = home.join("Library").join("Caches");

    let mut found = vec![];

    let support_rels = &[
        "Code/User/workspaceStorage",
        "Code/User/globalStorage",
        "Cursor/User/workspaceStorage",
        "Cursor/User/globalStorage",
        "Claude",
        "Windsurf/User/workspaceStorage",
        "claude-cli",
        "com.anthropic.claude",
        "com.openai.chat",
        "GitHub Copilot",
        "ollama",
        "Tabnine",
        "continue",
        "Codeium",
        "cursor",
    ];
    for rel in support_rels {
        let p = app_support.join(rel);
        if p.exists() { found.push(p); }
    }
    for rel in &["Code", "Cursor", "Claude"] {
        let p = logs.join(rel);
        if p.exists() { found.push(p); }
    }
    for rel in &["com.anthropic.claude", "com.todesktop.cursor", "Ollama"] {
        let p = caches.join(rel);
        if p.exists() { found.push(p); }
    }
    found
}

fn detect_linux_app_data(home: &Path) -> Vec<PathBuf> {
    let config      = home.join(".config");
    let local_share = home.join(".local").join("share");
    let mut found   = vec![];

    let config_rels = &[
        "Code/User/workspaceStorage",
        "Code/User/globalStorage",
        "cursor/User/workspaceStorage",
        "cursor/User/globalStorage",
        "Claude",
        "windsurf/User/workspaceStorage",
        "github-copilot",
        "ollama",
        "tabnine",
        "continue",
        "codeium",
    ];
    for rel in config_rels {
        let p = config.join(rel);
        if p.exists() { found.push(p); }
    }
    for rel in &["code/logs", "cursor/logs", "ollama"] {
        let p = local_share.join(rel);
        if p.exists() { found.push(p); }
    }
    found
}

// ── Tests ─────────────────────────────────────────────────────────────────────

#[cfg(test)]
mod tests {
    use super::*;
    use tempfile::TempDir;

    // Helper: assert no missing paths and print a summary
    fn assert_all_found(label: &str, found: &[PathBuf], missing: &[&str]) {
        if !missing.is_empty() {
            panic!(
                "{}: {} paths missing:\n  {}",
                label,
                missing.len(),
                missing.join("\n  ")
            );
        }
        println!("{}: ✓ {} paths detected", label, found.len());
    }

    #[test]
    fn test_home_dotfiles_detected() {
        let tmp = TempDir::new().unwrap();
        let home = tmp.path();
        create_home_dotfiles(home);

        let found = detect_home_dotfiles(home);
        let found_strs: Vec<String> = found
            .iter()
            .map(|p| p.file_name().unwrap().to_string_lossy().to_string())
            .collect();

        let (_, missing) = check_paths(home, HOME_DOTFILES);
        assert!(
            missing.is_empty(),
            "Home dotfiles not all created: {:?}",
            missing
        );

        // Every created dotfile should be detected
        for dir in HOME_DOTFILES {
            let name = Path::new(dir)
                .file_name()
                .unwrap()
                .to_string_lossy()
                .to_string();
            assert!(
                found_strs.contains(&name),
                "dotfile '{}' not detected",
                dir
            );
        }
        println!("test_home_dotfiles_detected: ✓ {}/{} found", found.len(), HOME_DOTFILES.len());
    }

    #[test]
    fn test_macos_app_data_paths_detected() {
        let tmp = TempDir::new().unwrap();
        let home = tmp.path();
        create_macos_home(home);

        let found = detect_macos_app_data(home);
        assert!(
            !found.is_empty(),
            "macOS: no app data paths detected"
        );

        // Spot-check key paths
        let key_paths = [
            "Library/Application Support/Code/User/workspaceStorage",
            "Library/Application Support/Claude",
            "Library/Application Support/ollama",
            "Library/Application Support/GitHub Copilot",
            "Library/Logs/Code",
            "Library/Caches/com.anthropic.claude",
        ];
        for rel in &key_paths {
            let p = home.join(rel);
            assert!(
                found.contains(&p),
                "macOS: expected path not detected: {}",
                rel
            );
        }
        println!("test_macos_app_data_paths_detected: ✓ {}/{} key paths found",
            key_paths.len(), key_paths.len());
    }

    #[test]
    fn test_linux_app_data_paths_detected() {
        let tmp = TempDir::new().unwrap();
        let home = tmp.path();
        create_linux_home(home);

        let found = detect_linux_app_data(home);
        assert!(
            !found.is_empty(),
            "Linux: no app data paths detected"
        );

        let key_paths = [
            ".config/Code/User/workspaceStorage",
            ".config/cursor/User/workspaceStorage",
            ".config/Claude",
            ".config/github-copilot",
            ".config/ollama",
            ".local/share/code/logs",
        ];
        for rel in &key_paths {
            let p = home.join(rel);
            assert!(
                found.contains(&p),
                "Linux: expected path not detected: {}",
                rel
            );
        }
        println!("test_linux_app_data_paths_detected: ✓ {}/{} key paths found",
            key_paths.len(), key_paths.len());
    }

    #[test]
    fn test_macos_dotfiles_plus_app_data_no_duplicates() {
        let tmp = TempDir::new().unwrap();
        let home = tmp.path();
        create_macos_home(home);

        let mut all: Vec<PathBuf> = detect_home_dotfiles(home);
        all.extend(detect_macos_app_data(home));

        // Check no duplicates
        let mut seen = std::collections::HashSet::new();
        for p in &all {
            assert!(seen.insert(p.clone()), "Duplicate path: {:?}", p);
        }
        println!("test_macos_dotfiles_plus_app_data_no_duplicates: ✓ {} unique paths", all.len());
    }

    #[test]
    fn test_linux_dotfiles_plus_app_data_no_duplicates() {
        let tmp = TempDir::new().unwrap();
        let home = tmp.path();
        create_linux_home(home);

        let mut all: Vec<PathBuf> = detect_home_dotfiles(home);
        all.extend(detect_linux_app_data(home));

        let mut seen = std::collections::HashSet::new();
        for p in &all {
            assert!(seen.insert(p.clone()), "Duplicate path: {:?}", p);
        }
        println!("test_linux_dotfiles_plus_app_data_no_duplicates: ✓ {} unique paths", all.len());
    }

    #[test]
    fn test_nonexistent_paths_not_returned() {
        let tmp = TempDir::new().unwrap();
        let home = tmp.path();
        // Don't create anything — empty home

        let dotfiles = detect_home_dotfiles(home);
        let macos    = detect_macos_app_data(home);
        let linux    = detect_linux_app_data(home);

        assert!(dotfiles.is_empty(), "Empty home should yield no dotfiles");
        assert!(macos.is_empty(),    "Empty home should yield no macOS paths");
        assert!(linux.is_empty(),    "Empty home should yield no Linux paths");
        println!("test_nonexistent_paths_not_returned: ✓");
    }
}

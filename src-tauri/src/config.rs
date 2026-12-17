use dirs::home_dir;
use std::path::PathBuf;

/// All home-directory dotfile candidates, shared by both runtime detection
/// and the mock-filesystem tests.
pub const HOME_DOTFILE_CANDIDATES: &[(&str, &str)] = &[
    (".kiro",           "Kiro"),
    (".kiro-shared",    "Kiro"),
    (".orca",           "Orca"),
    ("orca",            "Orca"),
    (".claude",         "Claude"),
    ("Claude",          "Claude"),
    (".cursor",         "Cursor"),
    (".copilot",        "Copilot"),
    (".codex",          "Codex"),
    (".gemini",         "Gemini"),
    (".continue",       "Continue"),
    (".roo",            "Roo"),
    (".aider-desk",     "Aider"),
    (".augment",        "Augment"),
    (".codeium",        "Codeium"),
    (".tabnine",        "Tabnine"),
    (".qwen",           "Qwen"),
    (".ollama",         "Ollama"),
    (".openhands",      "OpenHands"),
    (".grok",           "Grok"),
    (".grokbot",        "Grok"),
    (".lingma",         "Lingma"),
    (".trae",           "Trae"),
    (".trae-cn",        "Trae"),
    (".zencoder",       "Zencoder"),
    (".kilocode",       "Kilocode"),
    (".junie",          "Junie"),
    (".codebuddy",      "Codebuddy"),
    (".factory",        "Factory"),
    (".forge",          "Forge"),
    (".neovate",        "Neovate"),
    (".rovodev",        "Rovodev"),
    (".agents",         "Agents"),
    (".vibe",           "Vibe"),
    (".hermes",         "Hermes"),
    (".pi",             "Pi"),
    (".t3",             "T3"),
    (".qoder",          "Qoder"),
    (".qoder-cn",       "Qoder"),
    (".reasonix",       "Reasonix"),
    (".terramind",      "Terramind"),
    (".zcode",          "Zcode"),
    (".ona",            "Ona"),
    (".pochi",          "Pochi"),
    (".jazz",           "Jazz"),
    (".codemaker",      "Codemaker"),
    (".openclaw",       "Openclaw"),
    (".cloudroom",      "Cloudroom"),
    (".gui-cloudroom",  "Cloudroom"),
    (".moxby",          "Moxby"),
    (".caveman",        "Caveman"),
    (".iflow",          "IFlow"),
    (".inferencesh",    "Inferencesh"),
    (".cua-driver",     "CuaDriver"),
    (".aside",          "Aside"),
    (".cagent",         "Cagent"),
    (".autohand",       "Autohand"),
    (".commandcode",    "Commandcode"),
    (".mcpjam",         "Mcpjam"),
    (".astrbot",        "Astrbot"),
    (".mux",            "Mux"),
    (".bob",            "Bob"),
];

/// Returns all default watch paths based on known AI tool directories.
/// Only returns paths that actually exist on this machine.
pub fn default_watch_paths() -> Vec<(PathBuf, &'static str)> {
    let home = match home_dir() {
        Some(h) => h,
        None => return vec![],
    };

    // ── Home-directory dotfiles (same on all platforms) ───────────────────────
    let mut results: Vec<(PathBuf, &'static str)> = HOME_DOTFILE_CANDIDATES
        .iter()
        .filter_map(|(dir, label)| {
            let path = home.join(dir);
            if path.exists() { Some((path, *label)) } else { None }
        })
        .collect();

    // ── Platform-specific app data paths ─────────────────────────────────────
    results.extend(platform_app_data_paths(&home));

    // NOTE: %TEMP% is intentionally excluded — it receives thousands of
    // events per minute on a busy machine and causes the watcher to
    // overwhelm the event queue. Users can add it manually in Settings.

    results
}

/// Returns common workspace root directories to watch for per-project
/// AI subdirectories (.kiro/, .agents/, .claude/, etc.).
pub fn workspace_watch_paths() -> Vec<(PathBuf, &'static str)> {
    let home = match home_dir() {
        Some(h) => h,
        None => return vec![],
    };

    let candidates = [
        home.join("Desktop"),
        home.join("Documents"),
        home.join("Projects"),
        home.join("projects"),
        home.join("dev"),
        home.join("src"),
        home.join("code"),
        home.join("repos"),
        home.join("workspace"),
    ];

    candidates
        .into_iter()
        .filter(|p| p.exists())
        .map(|p| (p, "Workspace"))
        .collect()
}

// ── Platform helpers ──────────────────────────────────────────────────────────

#[cfg(target_os = "windows")]
fn platform_app_data_paths(home: &PathBuf) -> Vec<(PathBuf, &'static str)> {
    let mut extra = vec![];

    if let Ok(appdata) = std::env::var("APPDATA") {
        let base = PathBuf::from(&appdata);
        let paths: &[(&str, &str)] = &[
            // Logs only — workspaceStorage is too high-volume by default
            ("Code\\logs",    "VSCode"),
            ("Cursor\\logs",  "Cursor"),
            ("Claude",        "Claude"),
            ("Windsurf\\logs","Codeium"),
        ];
        for (rel, label) in paths {
            let p = base.join(rel);
            if p.exists() { extra.push((p, *label)); }
        }
    }

    if let Ok(localappdata) = std::env::var("LOCALAPPDATA") {
        let base = PathBuf::from(&localappdata);
        let paths: &[(&str, &str)] = &[
            ("github-copilot",  "Copilot"),
            ("Ollama",          "Ollama"),
            ("AnthropicClaude", "Claude"),
        ];
        for (rel, label) in paths {
            let p = base.join(rel);
            if p.exists() { extra.push((p, *label)); }
        }
    }

    extra
}

#[cfg(target_os = "macos")]
fn platform_app_data_paths(home: &PathBuf) -> Vec<(PathBuf, &'static str)> {
    let mut extra = vec![];
    let app_support = home.join("Library").join("Application Support");
    let logs        = home.join("Library").join("Logs");
    let caches      = home.join("Library").join("Caches");

    // Logs and app bundles only — workspaceStorage excluded for volume
    let support_paths: &[(&str, &str)] = &[
        ("Claude",               "Claude"),
        ("claude-cli",           "Claude"),
        ("com.anthropic.claude", "Claude"),
        ("com.openai.chat",      "OpenAI"),
        ("GitHub Copilot",       "Copilot"),
        ("ollama",               "Ollama"),
        ("Tabnine",              "Tabnine"),
        ("continue",             "Continue"),
        ("Codeium",              "Codeium"),
    ];
    for (rel, label) in support_paths {
        let p = app_support.join(rel);
        if p.exists() { extra.push((p, *label)); }
    }

    for (rel, label) in &[("Code", "VSCode"), ("Cursor", "Cursor"), ("Claude", "Claude")] {
        let p = logs.join(rel);
        if p.exists() { extra.push((p, *label)); }
    }

    for (rel, label) in &[
        ("com.anthropic.claude", "Claude"),
        ("com.todesktop.cursor", "Cursor"),
        ("Ollama",               "Ollama"),
    ] {
        let p = caches.join(rel);
        if p.exists() { extra.push((p, *label)); }
    }

    extra
}

#[cfg(target_os = "linux")]
fn platform_app_data_paths(home: &PathBuf) -> Vec<(PathBuf, &'static str)> {
    let mut extra = vec![];
    let config      = home.join(".config");
    let local_share = home.join(".local").join("share");

    // Config dirs — exclude workspaceStorage for volume
    for (rel, label) in &[
        ("Claude",         "Claude"),
        ("github-copilot", "Copilot"),
        ("ollama",         "Ollama"),
        ("tabnine",        "Tabnine"),
        ("continue",       "Continue"),
        ("codeium",        "Codeium"),
    ] {
        let p = config.join(rel);
        if p.exists() { extra.push((p, *label)); }
    }

    for (rel, label) in &[
        ("code/logs",   "VSCode"),
        ("cursor/logs", "Cursor"),
        ("ollama",      "Ollama"),
    ] {
        let p = local_share.join(rel);
        if p.exists() { extra.push((p, *label)); }
    }

    extra
}

#[cfg(not(any(target_os = "windows", target_os = "macos", target_os = "linux")))]
fn platform_app_data_paths(_home: &PathBuf) -> Vec<(PathBuf, &'static str)> {
    vec![]
}

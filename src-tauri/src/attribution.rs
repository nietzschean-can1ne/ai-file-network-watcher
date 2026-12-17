use std::path::Path;

/// Maps a file path to the AI tool that owns it.
pub fn attribute_path(path: &Path) -> Option<&'static str> {
    let path_str = path.to_string_lossy().to_lowercase();
    let path_str = path_str.replace('\\', "/");

    for (tool, patterns) in TOOL_PATTERNS {
        for pattern in *patterns {
            if path_str.contains(pattern) {
                return Some(tool);
            }
        }
    }

    None
}

/// Returns all known tool names.
pub fn all_tools() -> Vec<&'static str> {
    TOOL_PATTERNS.iter().map(|(name, _)| *name).collect()
}

/// (tool_name, [path_substrings_to_match])
pub static TOOL_PATTERNS: &[(&str, &[&str])] = &[
    // Kiro / Orca
    ("Kiro",         &["/.kiro/", "/kiro/", "\\kiro\\"]),
    ("Orca",         &["/.orca/", "/orca/", "\\orca\\"]),

    // Claude / Anthropic
    ("Claude",       &["/.claude/", "/claude/", "\\claude\\", ".claude.json", "anthropicclaude"]),

    // Cursor
    ("Cursor",       &["/.cursor/", "/cursor/", "\\cursor\\"]),

    // GitHub Copilot
    ("Copilot",      &["/.copilot/", "/copilot/", "\\copilot\\", "github-copilot"]),

    // OpenAI Codex
    ("Codex",        &["/.codex/", "/codex/", "\\codex\\"]),

    // Google Gemini
    ("Gemini",       &["/.gemini/", "/gemini/", "\\gemini\\"]),

    // Continue
    ("Continue",     &["/.continue/", "/continue/", "\\continue\\"]),

    // Roo / Roo-Cline
    ("Roo",          &["/.roo/", "/roo/", "\\roo\\"]),

    // Aider
    ("Aider",        &["/.aider", "/aider", "\\aider"]),

    // Augment
    ("Augment",      &["/.augment/", "/augment/", "\\augment\\"]),

    // Codeium / Windsurf
    ("Codeium",      &["/.codeium/", "/codeium/", "\\codeium\\", "/windsurf/", "\\windsurf\\"]),

    // Tabnine
    ("Tabnine",      &["/.tabnine/", "/tabnine/", "\\tabnine\\"]),

    // Qwen
    ("Qwen",         &["/.qwen/", "/qwen/", "\\qwen\\"]),

    // Ollama
    ("Ollama",       &["/.ollama/", "/ollama/", "\\ollama\\"]),

    // OpenHands
    ("OpenHands",    &["/.openhands/", "/openhands/", "\\openhands\\"]),

    // Grok
    ("Grok",         &["/.grok/", "/.grokbot/", "/grok/", "\\grok\\"]),

    // Lingma (Alibaba)
    ("Lingma",       &["/.lingma/", "/lingma/", "\\lingma\\"]),

    // Trae
    ("Trae",         &["/.trae/", "/.trae-cn/", "/trae/", "\\trae\\"]),

    // Zencoder
    ("Zencoder",     &["/.zencoder/", "/zencoder/", "\\zencoder\\"]),

    // Kilocode
    ("Kilocode",     &["/.kilocode/", "/kilocode/", "\\kilocode\\"]),

    // Junie (JetBrains)
    ("Junie",        &["/.junie/", "/junie/", "\\junie\\"]),

    // Codebuddy
    ("Codebuddy",    &["/.codebuddy/", "/codebuddy/", "\\codebuddy\\"]),

    // Factory
    ("Factory",      &["/.factory/", "/factory/", "\\factory\\"]),

    // Forge
    ("Forge",        &["/.forge/", "/forge/", "\\forge\\"]),

    // Neovate
    ("Neovate",      &["/.neovate/", "/neovate/", "\\neovate\\"]),

    // Rovodev (Atlassian)
    ("Rovodev",      &["/.rovodev/", "/rovodev/", "\\rovodev\\"]),

    // Agents (generic)
    ("Agents",       &["/.agents/", "/agents/", "\\agents\\"]),

    // Vibe
    ("Vibe",         &["/.vibe/", "/vibe/", "\\vibe\\"]),

    // Hermes
    ("Hermes",       &["/.hermes/", "/hermes/", "\\hermes\\"]),

    // Pi
    ("Pi",           &["/.pi/", "/.pi-node/", "\\pi\\"]),

    // T3
    ("T3",           &["/.t3/", "/t3/", "\\t3\\"]),

    // Qoder
    ("Qoder",        &["/.qoder/", "/.qoder-cn/", "/qoder/", "\\qoder\\"]),

    // Reasonix
    ("Reasonix",     &["/.reasonix/", "/reasonix/", "\\reasonix\\"]),

    // Terramind
    ("Terramind",    &["/.terramind/", "/terramind/", "\\terramind\\"]),

    // Zcode
    ("Zcode",        &["/.zcode/", "/zcode/", "\\zcode\\"]),

    // Ona
    ("Ona",          &["/.ona/", "/ona/", "\\ona\\"]),

    // Pochi
    ("Pochi",        &["/.pochi/", "/pochi/", "\\pochi\\"]),

    // Jazz
    ("Jazz",         &["/.jazz/", "/jazz/", "\\jazz\\"]),

    // Codemaker
    ("Codemaker",    &["/.codemaker/", "/codemaker/", "\\codemaker\\"]),

    // Openclaw
    ("Openclaw",     &["/.openclaw/", "/openclaw/", "\\openclaw\\"]),

    // Cloudroom
    ("Cloudroom",    &["/.cloudroom/", "/.gui-cloudroom/", "/cloudroom/", "\\cloudroom\\"]),

    // Moxby
    ("Moxby",        &["/.moxby/", "/moxby/", "\\moxby\\"]),

    // Caveman
    ("Caveman",      &["/.caveman/", "/caveman/", "\\caveman\\"]),

    // IFlow
    ("IFlow",        &["/.iflow/", "/iflow/", "\\iflow\\"]),

    // Inferencesh
    ("Inferencesh",  &["/.inferencesh/", "/inferencesh/", "\\inferencesh\\"]),

    // CUA Driver
    ("CuaDriver",    &["/.cua-driver/", "/cua-driver/", "\\cua-driver\\"]),

    // Aside
    ("Aside",        &["/.aside/", "/aside/", "\\aside\\"]),

    // Cagent
    ("Cagent",       &["/.cagent/", "/cagent/", "\\cagent\\"]),

    // Autohand
    ("Autohand",     &["/.autohand/", "/autohand/", "\\autohand\\"]),

    // Commandcode
    ("Commandcode",  &["/.commandcode/", "/commandcode/", "\\commandcode\\"]),

    // Mcpjam
    ("Mcpjam",       &["/.mcpjam/", "/mcpjam/", "\\mcpjam\\"]),

    // Astrbot
    ("Astrbot",      &["/.astrbot/", "/astrbot/", "\\astrbot\\"]),

    // VS Code extension storage
    ("VSCode",       &["/code/user/workspacestorage/", "/code/user/globalstorage/", "/code/logs/",
                       "\\code\\user\\workspacestorage\\", "\\code\\user\\globalstorage\\"]),

    // Git internals touched by agents
    ("Git",          &["/.git/commit_editmsg", "/.git/fetch_head", "/.git/orig_head",
                       "/.git/merge_msg", "\\.git\\commit_editmsg", "\\.git\\fetch_head"]),

    // Temp
    ("Temp",         &["/temp/", "\\temp\\"]),
];

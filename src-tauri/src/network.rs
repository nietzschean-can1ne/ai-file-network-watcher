///
/// Network monitor — tracks outbound connections to known LLM provider APIs.
///
/// Strategy: poll active TCP connections every 3 seconds using platform-native
/// tools, match hostnames against the provider registry, attribute to a local
/// tool by process name, and emit events.
///
/// Hostname resolution: each platform runs its connection tool WITHOUT the
/// numeric-only flag (-n) so the OS kernel resolves hostnames natively —
/// no PowerShell, no dscacheutil, no getent, no child processes for DNS.
///
/// Platform implementations:
///   Windows — `netstat -o`    + `tasklist`           (kernel resolves hostnames)
///   macOS   — `lsof -i TCP -P` + `ps -p <pid> -o comm=`  (kernel resolves hostnames)
///   Linux   — `ss -tp`        + `/proc/<pid>/comm`   (kernel resolves hostnames)

use crate::{db::NetworkEvent, AppState};
use chrono::Utc;
use log::{error, info};
use serde::Serialize;
use std::{
    collections::HashMap,
    time::Duration,
};
use tauri::{AppHandle, Emitter, Manager};
use uuid::Uuid;

// ── Provider registry ─────────────────────────────────────────────────────────

#[derive(Debug, Clone, Serialize)]
pub struct ProviderInfo {
    pub name: &'static str,
    pub color: &'static str,
}

/// (hostname_substring, provider_name, hex_color)
pub static PROVIDER_HOSTS: &[(&str, &str, &str)] = &[
    // Anthropic / Claude
    ("api.anthropic.com",                 "Anthropic",    "#d97757"),
    ("claude.ai",                         "Anthropic",    "#d97757"),
    ("anthropic.com",                     "Anthropic",    "#d97757"),
    // OpenAI / ChatGPT / Codex
    ("api.openai.com",                    "OpenAI",       "#10a37f"),
    ("chatgpt.com",                       "OpenAI",       "#10a37f"),
    ("openai.com",                        "OpenAI",       "#10a37f"),
    ("oaidalleapiprodscus",               "OpenAI",       "#10a37f"),
    ("api.openai.azure.com",              "OpenAI",       "#10a37f"),
    // Google Gemini / Vertex AI
    ("generativelanguage.googleapis.com", "Google",       "#4285f4"),
    ("aiplatform.googleapis.com",         "Google",       "#4285f4"),
    ("vertexai.googleapis.com",           "Google",       "#4285f4"),
    ("gemini.google.com",                 "Google",       "#4285f4"),
    // Mistral
    ("api.mistral.ai",                    "Mistral",      "#ff7000"),
    ("mistral.ai",                        "Mistral",      "#ff7000"),
    // Cohere
    ("api.cohere.com",                    "Cohere",       "#39594d"),
    ("api.cohere.ai",                     "Cohere",       "#39594d"),
    // Groq
    ("api.groq.com",                      "Groq",         "#f55036"),
    // Together AI
    ("api.together.xyz",                  "Together",     "#7c3aed"),
    ("api.together.ai",                   "Together",     "#7c3aed"),
    // Fireworks AI
    ("api.fireworks.ai",                  "Fireworks",    "#ff6b35"),
    // Perplexity
    ("api.perplexity.ai",                 "Perplexity",   "#20b2aa"),
    ("perplexity.ai",                     "Perplexity",   "#20b2aa"),
    // xAI / Grok
    ("api.x.ai",                          "xAI",          "#1da1f2"),
    ("x.ai",                              "xAI",          "#1da1f2"),
    // Amazon Bedrock
    ("bedrock-runtime.",                  "AWS Bedrock",  "#ff9900"),
    ("bedrock.",                          "AWS Bedrock",  "#ff9900"),
    // Hugging Face
    ("api-inference.huggingface.co",      "HuggingFace",  "#ff9d00"),
    ("huggingface.co",                    "HuggingFace",  "#ff9d00"),
    // Replicate
    ("api.replicate.com",                 "Replicate",    "#8b5cf6"),
    // Deepseek
    ("api.deepseek.com",                  "Deepseek",     "#4f46e5"),
    // Qwen / Alibaba
    ("dashscope.aliyuncs.com",            "Qwen",         "#ff6a00"),
    // Moonshot / Kimi
    ("api.moonshot.cn",                   "Moonshot",     "#6366f1"),
    // Baidu Ernie
    ("aip.baidubce.com",                  "Baidu",        "#2932e1"),
    // Zhipu / GLM
    ("open.bigmodel.cn",                  "Zhipu",        "#1677ff"),
    // Ollama (local — must be last so more-specific entries match first)
    ("localhost",                         "Ollama",       "#4ade80"),
    ("127.0.0.1",                         "Ollama",       "#4ade80"),
    ("::1",                               "Ollama",       "#4ade80"),
];

/// Process name substrings → tool name
pub static TOOL_PROCESS_NAMES: &[(&str, &str)] = &[
    ("claude",    "Claude"),
    ("cursor",    "Cursor"),
    ("kiro",      "Kiro"),
    ("orca",      "Orca"),
    ("copilot",   "Copilot"),
    ("codex",     "Codex"),
    ("continue",  "Continue"),
    ("cline",     "Cline"),
    ("roo",       "Roo"),
    ("aider",     "Aider"),
    ("windsurf",  "Windsurf"),
    ("codeium",   "Codeium"),
    ("tabnine",   "Tabnine"),
    ("ollama",    "Ollama"),
    ("gemini",    "Gemini"),
    ("node",      "Node.js"),
    ("python",    "Python"),
    ("python3",   "Python"),
    ("code",      "VSCode"),
    ("electron",  "Electron App"),
];

pub fn attribute_host(host: &str) -> Option<(&'static str, &'static str)> {
    let h = host.to_lowercase();
    for (pattern, provider, color) in PROVIDER_HOSTS {
        if h.contains(pattern) {
            return Some((provider, color));
        }
    }
    None
}

pub fn attribute_process(process_name: &str) -> &'static str {
    let n = process_name.to_lowercase();
    for (pattern, tool) in TOOL_PROCESS_NAMES {
        if n.contains(pattern) {
            return tool;
        }
    }
    "Unknown"
}

pub fn all_providers() -> Vec<(&'static str, &'static str)> {
    let mut seen = std::collections::HashSet::new();
    let mut result = vec![];
    for (_, provider, color) in PROVIDER_HOSTS {
        if seen.insert(*provider) {
            result.push((*provider, *color));
        }
    }
    result
}

// ── Seen-connection deduplicator ──────────────────────────────────────────────

pub(crate) struct SeenConnections {
    seen: HashMap<String, std::time::Instant>,
}

impl SeenConnections {
    pub(crate) fn new() -> Self { Self { seen: HashMap::new() } }

    pub(crate) fn is_new(&mut self, key: &str) -> bool {
        let now = std::time::Instant::now();
        self.seen.retain(|_, t| t.elapsed() < Duration::from_secs(30));
        if self.seen.contains_key(key) {
            false
        } else {
            self.seen.insert(key.to_string(), now);
            true
        }
    }
}

// ── Platform: shared connection type ─────────────────────────────────────────

/// (foreign_addr_or_hostname, port, pid)
type Connection = (String, u16, u32);

// ── Platform: Windows ─────────────────────────────────────────────────────────

#[cfg(target_os = "windows")]
mod platform {
    use std::process::Command;

    /// Parse `netstat -o` output (WITHOUT -n so OS resolves hostnames natively).
    /// This avoids any userspace DNS — the kernel does it internally.
    pub fn get_connections() -> Vec<super::Connection> {
        let out = match Command::new("netstat").args(["-o"]).output() {
            Ok(o) => o,
            Err(_) => return vec![],
        };
        let text = String::from_utf8_lossy(&out.stdout);
        let mut result = vec![];

        for line in text.lines() {
            let parts: Vec<&str> = line.split_whitespace().collect();
            // TCP  local  foreign  ESTABLISHED  pid
            if parts.len() < 5 { continue; }
            if !parts[0].eq_ignore_ascii_case("tcp") { continue; }
            if !parts[3].eq_ignore_ascii_case("established") { continue; }

            let pid: u32 = parts[4].parse().unwrap_or(0);
            if let Some((addr, port)) = split_addr_port(parts[2]) {
                if is_tracked_port(port) {
                    result.push((addr, port, pid));
                }
            }
        }
        result
    }

    /// Look up process name from PID using `tasklist`.
    pub fn process_name(pid: u32) -> String {
        let out = Command::new("tasklist")
            .args(["/FI", &format!("PID eq {}", pid), "/FO", "CSV", "/NH"])
            .output();
        if let Ok(o) = out {
            let s = String::from_utf8_lossy(&o.stdout);
            if let Some(line) = s.lines().next() {
                let parts: Vec<&str> = line.split(',').collect();
                if !parts.is_empty() {
                    return parts[0].trim_matches('"').to_string();
                }
            }
        }
        format!("pid:{}", pid)
    }

    /// No-op: netstat without -n already returns hostnames.
    /// For any remaining raw IPs, use the shared Rust DNS cache.
    pub fn resolve(addr: &str) -> String {
        addr.trim_matches(|c| c == '[' || c == ']').to_string()
    }

    fn split_addr_port(s: &str) -> Option<(String, u16)> {
        if s.starts_with('[') {
            let close = s.find(']')?;
            let addr = s[1..close].to_string();
            let port: u16 = s[close+2..].parse().ok()?;
            return Some((addr, port));
        }
        let colon = s.rfind(':')?;
        let addr = s[..colon].to_string();
        let port: u16 = s[colon+1..].parse().ok()?;
        Some((addr, port))
    }

    fn is_tracked_port(port: u16) -> bool {
        matches!(port, 80 | 443 | 8080 | 8443 | 11434)
    }
}

// ── Platform: macOS ───────────────────────────────────────────────────────────

#[cfg(target_os = "macos")]
mod platform {
    use std::process::Command;

    /// Parse `lsof -i TCP -P` (WITHOUT -n so OS resolves hostnames).
    pub fn get_connections() -> Vec<super::Connection> {
        let out = match Command::new("lsof").args(["-i", "TCP", "-P"]).output() {
            Ok(o) => o,
            Err(_) => return vec![],
        };
        let text = String::from_utf8_lossy(&out.stdout);
        let mut result = vec![];

        for line in text.lines() {
            if !line.contains("ESTABLISHED") { continue; }
            let parts: Vec<&str> = line.split_whitespace().collect();
            if parts.len() < 9 { continue; }
            let pid: u32 = parts[1].parse().unwrap_or(0);
            let name = parts[8];
            let remote = if let Some(arrow) = name.find("->") {
                &name[arrow+2..]
            } else {
                continue;
            };
            if let Some((addr, port)) = split_addr_port(remote) {
                if is_tracked_port(port) {
                    result.push((addr, port, pid));
                }
            }
        }
        result
    }

    pub fn process_name(pid: u32) -> String {
        let out = Command::new("ps").args(["-p", &pid.to_string(), "-o", "comm="]).output();
        match out {
            Ok(o) => String::from_utf8_lossy(&o.stdout).trim().to_string(),
            Err(_) => format!("pid:{}", pid),
        }
    }

    /// No-op: lsof without -n already returns hostnames.
    pub fn resolve(addr: &str) -> String {
        addr.trim_matches(|c| c == '[' || c == ']').to_string()
    }

    fn split_addr_port(s: &str) -> Option<(String, u16)> {
        let colon = s.rfind(':')?;
        Some((s[..colon].to_string(), s[colon+1..].parse().ok()?))
    }

    fn is_tracked_port(port: u16) -> bool {
        matches!(port, 80 | 443 | 8080 | 8443 | 11434)
    }
}

// ── Platform: Linux ───────────────────────────────────────────────────────────

#[cfg(target_os = "linux")]
mod platform {
    use std::process::Command;

    /// Parse `ss -tp` (WITHOUT -n so OS resolves hostnames natively).
    pub fn get_connections() -> Vec<super::Connection> {
        let out = match Command::new("ss").args(["-tp"]).output() {
            Ok(o) => o,
            Err(_) => match Command::new("netstat").args(["-tp"]).output() {
                Ok(o) => o,
                Err(_) => return vec![],
            },
        };
        let text = String::from_utf8_lossy(&out.stdout);
        let mut result = vec![];

        for line in text.lines() {
            if !line.starts_with("ESTAB") { continue; }
            let parts: Vec<&str> = line.split_whitespace().collect();
            if parts.len() < 6 { continue; }

            let pid = extract_pid(parts[5]);
            if let Some((addr, port)) = split_addr_port(parts[4]) {
                if is_tracked_port(port) {
                    result.push((addr, port, pid));
                }
            }
        }
        result
    }

    pub fn process_name(pid: u32) -> String {
        // /proc/<pid>/comm — no subprocess needed on Linux
        let comm_path = format!("/proc/{}/comm", pid);
        if let Ok(name) = std::fs::read_to_string(&comm_path) {
            return name.trim().to_string();
        }
        let out = Command::new("ps").args(["-p", &pid.to_string(), "-o", "comm="]).output();
        match out {
            Ok(o) => String::from_utf8_lossy(&o.stdout).trim().to_string(),
            Err(_) => format!("pid:{}", pid),
        }
    }

    /// No-op: ss without -n already returns hostnames.
    pub fn resolve(addr: &str) -> String {
        addr.trim_matches(|c| c == '[' || c == ']').to_string()
    }

    fn extract_pid(s: &str) -> u32 {
        if let Some(start) = s.find("pid=") {
            let rest = &s[start+4..];
            let end = rest.find(|c: char| !c.is_ascii_digit()).unwrap_or(rest.len());
            return rest[..end].parse().unwrap_or(0);
        }
        0
    }

    fn split_addr_port(s: &str) -> Option<(String, u16)> {
        if s.starts_with('[') {
            let close = s.find(']')?;
            let addr = s[1..close].to_string();
            let port: u16 = s[close+2..].parse().ok()?;
            return Some((addr, port));
        }
        let colon = s.rfind(':')?;
        Some((s[..colon].to_string(), s[colon+1..].parse().ok()?))
    }

    fn is_tracked_port(port: u16) -> bool {
        matches!(port, 80 | 443 | 8080 | 8443 | 11434)
    }
}

// ── Core detection pipeline (pure, platform-agnostic, testable) ──────────────

/// A simulated or real connection: (resolved_hostname, port, process_name).
/// This is what the platform layer produces after resolving IPs and PIDs.
#[derive(Debug, Clone, PartialEq)]
pub struct ResolvedConnection {
    pub host: String,
    pub port: u16,
    pub process: String,
}

/// Result of running one connection through the detection pipeline.
#[derive(Debug, Clone, PartialEq)]
pub struct DetectedCall {
    pub host: String,
    pub port: u16,
    pub provider: &'static str,
    pub tool: &'static str,
}

/// Process a batch of resolved connections through attribution + dedup.
/// Returns only new, attributable connections.
/// `seen` is passed in so callers (including tests) control dedup state.
pub fn process_connections(
    connections: &[ResolvedConnection],
    seen: &mut SeenConnections,
) -> Vec<DetectedCall> {
    let mut result = vec![];

    for conn in connections {
        let (provider, _color) = match attribute_host(&conn.host) {
            Some(p) => p,
            None => continue,
        };

        let key = format!("{}:{}:{}", conn.host, conn.port, conn.process);
        if !seen.is_new(&key) {
            continue;
        }

        let tool = attribute_process(&conn.process);

        result.push(DetectedCall {
            host: conn.host.clone(),
            port: conn.port,
            provider,
            tool,
        });
    }

    result
}

// ── Monitor loop (platform-agnostic) ─────────────────────────────────────────

pub async fn start_network_monitor(app: AppHandle) {
    info!("Network monitor started");

    let mut seen = SeenConnections::new();
    let mut interval = tokio::time::interval(Duration::from_secs(3));

    loop {
        interval.tick().await;

        // 1. Get raw (addr, port, pid) from the platform layer
        let raw = tokio::task::spawn_blocking(platform::get_connections)
            .await
            .unwrap_or_default();

        // 2. Resolve each addr → hostname and pid → process name
        let mut resolved = vec![];
        for (addr, port, pid) in raw {
            let host = {
                let a = addr.clone();
                tokio::task::spawn_blocking(move || platform::resolve(&a))
                    .await
                    .unwrap_or(addr)
            };
            let process = tokio::task::spawn_blocking(move || platform::process_name(pid))
                .await
                .unwrap_or_else(|_| format!("pid:{}", pid));
            resolved.push(ResolvedConnection { host, port, process });
        }

        // 3. Run through the pure detection pipeline
        let detected = process_connections(&resolved, &mut seen);

        // 4. Persist and emit each detected call
        for call in detected {
            let ev = NetworkEvent {
                id: Uuid::new_v4().to_string(),
                provider: call.provider.to_string(),
                tool: call.tool.to_string(),
                host: call.host.clone(),
                method: "CONNECT".to_string(),
                path: format!(":{}", call.port),
                status_code: None,
                request_bytes: None,
                response_bytes: None,
                duration_ms: None,
                timestamp: Utc::now(),
            };

            let state = app.state::<AppState>();
            if let Ok(db) = state.db.lock() {
                if let Err(e) = db.insert_network_event(&ev) {
                    error!("DB network insert: {}", e);
                }
            }

            let _ = app.emit("network-event", &ev);
            info!("Network: {} → {} via {} ({})", ev.tool, ev.provider, ev.host, ev.path);
        }
    }
}

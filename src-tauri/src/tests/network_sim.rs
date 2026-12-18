///
/// Network simulation tests.
///
/// These tests inject fake TCP connections (hostname, port, process name)
/// directly into the detection pipeline — no real sockets, no network,
/// no platform tools. They verify:
///
///   1. Provider attribution  — does the right provider name come back?
///   2. Tool attribution      — does the right tool name come back?
///   3. Deduplication         — same connection seen twice → emitted once
///   4. Unknown hosts         — non-AI hosts are silently dropped
///   5. Local Ollama          — localhost:11434 is detected correctly
///   6. Multi-connection poll — a mix of providers all resolved in one pass
///   7. All providers covered — every entry in PROVIDER_HOSTS matches at least once
///   8. Edge cases            — IPv6 addresses, mixed case, subdomains

#[cfg(test)]
mod tests {

use crate::network::{
    attribute_host, attribute_process, process_connections,
    ResolvedConnection, SeenConnections, PROVIDER_HOSTS, TOOL_PROCESS_NAMES,
};

// ── Helpers ───────────────────────────────────────────────────────────────────

fn conn(host: &str, port: u16, process: &str) -> ResolvedConnection {
    ResolvedConnection {
        host: host.to_string(),
        port,
        process: process.to_string(),
    }
}

fn run(connections: &[ResolvedConnection]) -> Vec<crate::network::DetectedCall> {
    let mut seen = SeenConnections::new();
    process_connections(connections, &mut seen)
}

// ── Provider attribution ──────────────────────────────────────────────────────

#[test]
fn test_anthropic_detected() {
    let result = run(&[conn("api.anthropic.com", 443, "claude")]);
    assert_eq!(result.len(), 1);
    assert_eq!(result[0].provider, "Anthropic");
    assert_eq!(result[0].tool, "Claude");
}

#[test]
fn test_openai_detected() {
    let result = run(&[conn("api.openai.com", 443, "cursor")]);
    assert_eq!(result.len(), 1);
    assert_eq!(result[0].provider, "OpenAI");
    assert_eq!(result[0].tool, "Cursor");
}

#[test]
fn test_google_gemini_detected() {
    let result = run(&[conn("generativelanguage.googleapis.com", 443, "gemini")]);
    assert_eq!(result.len(), 1);
    assert_eq!(result[0].provider, "Google");
    assert_eq!(result[0].tool, "Gemini");
}

#[test]
fn test_mistral_detected() {
    let result = run(&[conn("api.mistral.ai", 443, "node")]);
    assert_eq!(result.len(), 1);
    assert_eq!(result[0].provider, "Mistral");
    assert_eq!(result[0].tool, "Node.js");
}

#[test]
fn test_groq_detected() {
    let result = run(&[conn("api.groq.com", 443, "python")]);
    assert_eq!(result.len(), 1);
    assert_eq!(result[0].provider, "Groq");
    assert_eq!(result[0].tool, "Python");
}

#[test]
fn test_ollama_local_detected() {
    let result = run(&[conn("localhost", 11434, "ollama")]);
    assert_eq!(result.len(), 1);
    assert_eq!(result[0].provider, "Ollama");
    assert_eq!(result[0].tool, "Ollama");
}

#[test]
fn test_ollama_127_detected() {
    let result = run(&[conn("127.0.0.1", 11434, "ollama")]);
    assert_eq!(result.len(), 1);
    assert_eq!(result[0].provider, "Ollama");
}

#[test]
fn test_deepseek_detected() {
    let result = run(&[conn("api.deepseek.com", 443, "node")]);
    assert_eq!(result.len(), 1);
    assert_eq!(result[0].provider, "Deepseek");
}

#[test]
fn test_aws_bedrock_detected() {
    let result = run(&[conn("bedrock-runtime.us-east-1.amazonaws.com", 443, "python")]);
    assert_eq!(result.len(), 1);
    assert_eq!(result[0].provider, "AWS Bedrock");
}

#[test]
fn test_huggingface_detected() {
    let result = run(&[conn("api-inference.huggingface.co", 443, "python")]);
    assert_eq!(result.len(), 1);
    assert_eq!(result[0].provider, "HuggingFace");
}

#[test]
fn test_perplexity_detected() {
    let result = run(&[conn("api.perplexity.ai", 443, "node")]);
    assert_eq!(result.len(), 1);
    assert_eq!(result[0].provider, "Perplexity");
}

#[test]
fn test_xai_detected() {
    let result = run(&[conn("api.x.ai", 443, "node")]);
    assert_eq!(result.len(), 1);
    assert_eq!(result[0].provider, "xAI");
}

#[test]
fn test_cohere_detected() {
    let result = run(&[conn("api.cohere.com", 443, "python")]);
    assert_eq!(result.len(), 1);
    assert_eq!(result[0].provider, "Cohere");
}

#[test]
fn test_together_detected() {
    let result = run(&[conn("api.together.xyz", 443, "node")]);
    assert_eq!(result.len(), 1);
    assert_eq!(result[0].provider, "Together");
}

#[test]
fn test_qwen_detected() {
    let result = run(&[conn("dashscope.aliyuncs.com", 443, "python")]);
    assert_eq!(result.len(), 1);
    assert_eq!(result[0].provider, "Qwen");
}

// ── Tool attribution ──────────────────────────────────────────────────────────

#[test]
fn test_tool_kiro() {
    assert_eq!(attribute_process("kiro"), "Kiro");
}

#[test]
fn test_tool_orca() {
    assert_eq!(attribute_process("orca"), "Orca");
}

#[test]
fn test_tool_cursor() {
    assert_eq!(attribute_process("cursor"), "Cursor");
}

#[test]
fn test_tool_vscode() {
    assert_eq!(attribute_process("code"), "VSCode");
    assert_eq!(attribute_process("Code Helper (Renderer)"), "VSCode");
}

#[test]
fn test_tool_node_fallback() {
    // A node process we can't identify more specifically
    assert_eq!(attribute_process("node"), "Node.js");
}

#[test]
fn test_tool_python_fallback() {
    assert_eq!(attribute_process("python3"), "Python");
    assert_eq!(attribute_process("python"), "Python");
}

#[test]
fn test_tool_unknown() {
    assert_eq!(attribute_process("chrome"), "Unknown");
    assert_eq!(attribute_process("slack"), "Unknown");
    assert_eq!(attribute_process("zoom"), "Unknown");
}

#[test]
fn test_tool_process_name_case_insensitive() {
    assert_eq!(attribute_process("CLAUDE"), "Claude");
    assert_eq!(attribute_process("Cursor"), "Cursor");
    assert_eq!(attribute_process("OLLAMA"), "Ollama");
}

// ── Deduplication ─────────────────────────────────────────────────────────────

#[test]
fn test_same_connection_deduplicated() {
    let mut seen = SeenConnections::new();
    let conns = vec![conn("api.anthropic.com", 443, "claude")];

    let first  = process_connections(&conns, &mut seen);
    let second = process_connections(&conns, &mut seen);

    assert_eq!(first.len(),  1, "first poll should detect 1 connection");
    assert_eq!(second.len(), 0, "second poll of same connection should be deduplicated");
}

#[test]
fn test_different_processes_same_host_both_detected() {
    let mut seen = SeenConnections::new();

    // Two different tools connecting to the same provider simultaneously
    let batch = vec![
        conn("api.openai.com", 443, "cursor"),
        conn("api.openai.com", 443, "code"),
    ];

    let result = process_connections(&batch, &mut seen);
    assert_eq!(result.len(), 2, "two different processes to same host = two events");
    assert!(result.iter().all(|r| r.provider == "OpenAI"));
}

#[test]
fn test_same_host_different_port_both_detected() {
    let mut seen = SeenConnections::new();

    let batch = vec![
        conn("api.openai.com", 443,  "cursor"),
        conn("api.openai.com", 8443, "cursor"),
    ];

    let result = process_connections(&batch, &mut seen);
    assert_eq!(result.len(), 2, "same host on different ports = two events");
}

#[test]
fn test_dedup_key_includes_process() {
    let mut seen = SeenConnections::new();

    let r1 = process_connections(&[conn("api.anthropic.com", 443, "claude")], &mut seen);
    let r2 = process_connections(&[conn("api.anthropic.com", 443, "kiro")],   &mut seen);
    let r3 = process_connections(&[conn("api.anthropic.com", 443, "claude")], &mut seen);

    assert_eq!(r1.len(), 1, "claude→anthropic: first time");
    assert_eq!(r2.len(), 1, "kiro→anthropic:   different process, should fire");
    assert_eq!(r3.len(), 0, "claude→anthropic: duplicate, should be suppressed");
}

// ── Unknown / non-AI hosts dropped ───────────────────────────────────────────

#[test]
fn test_unknown_host_dropped() {
    let result = run(&[conn("google.com", 443, "chrome")]);
    assert_eq!(result.len(), 0);
}

#[test]
fn test_github_dropped() {
    let result = run(&[conn("github.com", 443, "code")]);
    assert_eq!(result.len(), 0);
}

#[test]
fn test_slack_dropped() {
    let result = run(&[conn("slack.com", 443, "slack")]);
    assert_eq!(result.len(), 0);
}

#[test]
fn test_empty_connections_returns_empty() {
    let result = run(&[]);
    assert_eq!(result.len(), 0);
}

// ── Multi-provider poll ───────────────────────────────────────────────────────

#[test]
fn test_mixed_provider_poll() {
    let batch = vec![
        conn("api.anthropic.com",                 443,   "claude"),
        conn("api.openai.com",                    443,   "cursor"),
        conn("generativelanguage.googleapis.com", 443,   "gemini"),
        conn("api.groq.com",                      443,   "node"),
        conn("localhost",                         11434, "ollama"),
        conn("api.mistral.ai",                    443,   "python"),
        conn("google.com",                        443,   "chrome"),   // should be dropped
        conn("github.com",                        443,   "code"),     // should be dropped
    ];

    let result = run(&batch);
    assert_eq!(result.len(), 6, "6 AI providers, 2 non-AI dropped");

    let providers: Vec<&str> = result.iter().map(|r| r.provider).collect();
    assert!(providers.contains(&"Anthropic"));
    assert!(providers.contains(&"OpenAI"));
    assert!(providers.contains(&"Google"));
    assert!(providers.contains(&"Groq"));
    assert!(providers.contains(&"Ollama"));
    assert!(providers.contains(&"Mistral"));
}

// ── Edge cases ────────────────────────────────────────────────────────────────

#[test]
fn test_subdomain_match() {
    // A realistic hostname: a regional bedrock endpoint
    let result = run(&[conn("bedrock-runtime.us-west-2.amazonaws.com", 443, "python")]);
    assert_eq!(result.len(), 1);
    assert_eq!(result[0].provider, "AWS Bedrock");
}

#[test]
fn test_azure_openai_endpoint() {
    let result = run(&[conn("my-deployment.api.openai.azure.com", 443, "cursor")]);
    assert_eq!(result.len(), 1);
    assert_eq!(result[0].provider, "OpenAI");
}

#[test]
fn test_case_insensitive_host_match() {
    // attribute_host lowercases the input before matching
    let result = attribute_host("API.ANTHROPIC.COM");
    assert!(result.is_some(), "host matching should be case-insensitive");
    assert_eq!(result.unwrap().0, "Anthropic");
}

#[test]
fn test_ipv6_loopback_ollama() {
    let result = run(&[conn("::1", 11434, "ollama")]);
    assert_eq!(result.len(), 1);
    assert_eq!(result[0].provider, "Ollama");
}

// ── Full coverage: every PROVIDER_HOSTS entry matches ────────────────────────

#[test]
fn test_all_provider_host_patterns_match() {
    let mut unmatched = vec![];

    for (pattern, expected_provider, _color) in PROVIDER_HOSTS {
        // Build a realistic hostname: use the pattern directly as the host
        let host = if pattern.ends_with('.') { format!("{}amazonaws.com", pattern) } else { pattern.to_string() };
        match attribute_host(&host) {
            Some((provider, _)) => {
                assert_eq!(
                    provider, *expected_provider,
                    "pattern '{}' matched '{}' but expected '{}'",
                    pattern, provider, expected_provider
                );
            }
            None => {
                unmatched.push(*pattern);
            }
        }
    }

    assert!(
        unmatched.is_empty(),
        "These PROVIDER_HOSTS patterns don't self-match:\n  {}",
        unmatched.join("\n  ")
    );
}

// ── Full coverage: every TOOL_PROCESS_NAMES entry matches ────────────────────

#[test]
fn test_all_tool_process_patterns_match() {
    let mut unmatched = vec![];

    for (pattern, expected_tool) in TOOL_PROCESS_NAMES {
        let result = attribute_process(pattern);
        if result != *expected_tool {
            unmatched.push(format!("'{}' → got '{}', want '{}'", pattern, result, expected_tool));
        }
    }

    assert!(
        unmatched.is_empty(),
        "Tool process patterns mismatch:\n  {}",
        unmatched.join("\n  ")
    );
}

// ── Realistic scenario: Kiro session using Claude ─────────────────────────────

#[test]
fn test_kiro_directing_claude_scenario() {
    let mut seen = SeenConnections::new();

    // Poll 1: Kiro opens a connection to Anthropic
    let poll1 = vec![conn("api.anthropic.com", 443, "kiro")];
    let r1 = process_connections(&poll1, &mut seen);
    assert_eq!(r1.len(), 1);
    assert_eq!(r1[0].tool, "Kiro");
    assert_eq!(r1[0].provider, "Anthropic");

    // Poll 2: same connection still open — deduplicated
    let r2 = process_connections(&poll1, &mut seen);
    assert_eq!(r2.len(), 0, "ongoing connection should not re-fire");

    // Poll 3: a second tool (Cursor) also calls OpenAI at the same time
    let poll3 = vec![
        conn("api.anthropic.com", 443, "kiro"),    // still open, still deduped
        conn("api.openai.com",    443, "cursor"),  // new
    ];
    let r3 = process_connections(&poll3, &mut seen);
    assert_eq!(r3.len(), 1);
    assert_eq!(r3[0].tool, "Cursor");
    assert_eq!(r3[0].provider, "OpenAI");
}

// ── Realistic scenario: parallel multi-tool session ───────────────────────────

#[test]
fn test_parallel_tools_scenario() {
    let mut seen = SeenConnections::new();

    // Multiple AI tools running concurrently
    let poll = vec![
        conn("api.anthropic.com",                 443, "kiro"),
        conn("api.anthropic.com",                 443, "claude"),    // different process
        conn("api.openai.com",                    443, "cursor"),
        conn("generativelanguage.googleapis.com", 443, "code"),
        conn("api.groq.com",                      443, "continue"),
        conn("localhost",                         11434, "ollama"),
    ];

    let result = process_connections(&poll, &mut seen);
    assert_eq!(result.len(), 6, "all 6 unique tool+host combos detected");

    // Verify tool attribution
    let kiro_call = result.iter().find(|r| r.tool == "Kiro").unwrap();
    assert_eq!(kiro_call.provider, "Anthropic");

    let claude_call = result.iter().find(|r| r.tool == "Claude").unwrap();
    assert_eq!(claude_call.provider, "Anthropic");

    let cursor_call = result.iter().find(|r| r.tool == "Cursor").unwrap();
    assert_eq!(cursor_call.provider, "OpenAI");
}

} // mod tests
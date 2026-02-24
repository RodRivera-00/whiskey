//! Tool progress formatting for streaming draft updates.
//!
//! Provides human-readable progress messages when tools are invoked,
//! suitable for display in Telegram draft messages or other streaming UIs.
//! Each built-in tool has a descriptive template; dynamic tools can supply
//! their own template with `{param}` placeholders at creation time.

use serde_json::Value;

/// Maximum length for displayed argument values after truncation.
const MAX_ARG_DISPLAY_LEN: usize = 80;

/// Maximum rendered progress message length.
const MAX_RENDERED_LEN: usize = 220;

/// Maximum number of placeholder substitutions per template.
const MAX_PLACEHOLDERS: usize = 10;

/// Keys whose values must be redacted in progress output.
const REDACTED_KEYS: &[&str] = &[
    "token",
    "password",
    "secret",
    "api_key",
    "apikey",
    "authorization",
    "credentials",
    "private_key",
    "access_token",
    "refresh_token",
    "bot_token",
];

/// Format a tool invocation as a human-readable progress string.
///
/// - `name`: tool name (e.g. `"shell"`, `"file_read"`)
/// - `args`: tool call arguments as a JSON value
/// - `progress_tpl`: optional user-defined template for dynamic tools
///
/// Returns a single-line progress string with emoji prefix and newline.
pub fn format_tool_progress(name: &str, args: &Value, progress_tpl: Option<&str>) -> String {
    // If a custom template is provided (dynamic tools), use it.
    if let Some(tpl) = progress_tpl {
        let rendered = render_template(tpl, args);
        return truncate_rendered(&rendered);
    }

    // Built-in tool templates.
    let msg = match name {
        // ── File operations ──────────────────────────────────────
        "file_read" => {
            let path = safe_str(args, "path");
            if path.is_empty() {
                "\u{1f4d6} Reading file".into()
            } else {
                format!(
                    "\u{1f4d6} Reading: {}",
                    truncate(&path, MAX_ARG_DISPLAY_LEN)
                )
            }
        }
        "file_write" => {
            let path = safe_str(args, "path");
            if path.is_empty() {
                "\u{270f}\u{fe0f} Writing file".into()
            } else {
                format!(
                    "\u{270f}\u{fe0f} Writing: {}",
                    truncate(&path, MAX_ARG_DISPLAY_LEN)
                )
            }
        }
        "file_edit" => {
            let path = safe_str(args, "path");
            if path.is_empty() {
                "\u{1f4dd} Editing file".into()
            } else {
                format!(
                    "\u{1f4dd} Editing: {}",
                    truncate(&path, MAX_ARG_DISPLAY_LEN)
                )
            }
        }
        "pdf_read" => {
            let path = safe_str(args, "path");
            if path.is_empty() {
                "\u{1f4c4} Reading PDF".into()
            } else {
                format!(
                    "\u{1f4c4} Reading PDF: {}",
                    truncate(&path, MAX_ARG_DISPLAY_LEN)
                )
            }
        }
        "image_info" => {
            let path = safe_str(args, "path");
            if path.is_empty() {
                "\u{1f5bc}\u{fe0f} Inspecting image".into()
            } else {
                format!(
                    "\u{1f5bc}\u{fe0f} Image: {}",
                    truncate(&path, MAX_ARG_DISPLAY_LEN)
                )
            }
        }

        // ── Shell ────────────────────────────────────────────────
        "shell" => {
            let cmd = safe_str(args, "command");
            if cmd.is_empty() {
                "\u{1f5a5}\u{fe0f} Running command".into()
            } else {
                format!(
                    "\u{1f5a5}\u{fe0f} Running: {}",
                    truncate(&cmd, MAX_ARG_DISPLAY_LEN)
                )
            }
        }

        // ── Search ───────────────────────────────────────────────
        "content_search" => {
            let pattern = safe_str(args, "pattern");
            if pattern.is_empty() {
                "\u{1f50d} Searching content".into()
            } else {
                format!(
                    "\u{1f50d} Searching: {}",
                    truncate(&pattern, MAX_ARG_DISPLAY_LEN)
                )
            }
        }
        "glob_search" => {
            let pattern = safe_str(args, "pattern");
            if pattern.is_empty() {
                "\u{1f4c2} Glob search".into()
            } else {
                format!(
                    "\u{1f4c2} Glob: {}",
                    truncate(&pattern, MAX_ARG_DISPLAY_LEN)
                )
            }
        }
        "web_search_tool" => {
            let query = safe_str(args, "query");
            if query.is_empty() {
                "\u{1f50e} Searching web".into()
            } else {
                format!(
                    "\u{1f50e} Searching: {}",
                    truncate(&query, MAX_ARG_DISPLAY_LEN)
                )
            }
        }

        // ── Memory ───────────────────────────────────────────────
        "memory_store" => {
            let key = safe_str(args, "key");
            if key.is_empty() {
                "\u{1f9e0} Storing memory".into()
            } else {
                format!("\u{1f9e0} Storing: {}", truncate(&key, MAX_ARG_DISPLAY_LEN))
            }
        }
        "memory_recall" => {
            let query = safe_str(args, "query");
            if query.is_empty() {
                "\u{1f9e0} Recalling memory".into()
            } else {
                format!(
                    "\u{1f9e0} Recalling: {}",
                    truncate(&query, MAX_ARG_DISPLAY_LEN)
                )
            }
        }
        "memory_forget" => {
            let key = safe_str(args, "key");
            if key.is_empty() {
                "\u{1f9e0} Forgetting memory".into()
            } else {
                format!(
                    "\u{1f9e0} Forgetting: {}",
                    truncate(&key, MAX_ARG_DISPLAY_LEN)
                )
            }
        }

        // ── Telegram ─────────────────────────────────────────────
        "telegram_send" => {
            let has_file = args
                .get("file_path")
                .and_then(Value::as_str)
                .is_some_and(|s| !s.is_empty());
            if has_file {
                "\u{1f4ce} Sending file".into()
            } else {
                "\u{1f4e8} Sending message".into()
            }
        }
        "telegram_edit" => "\u{270f}\u{fe0f} Editing message".into(),
        "telegram_delete" => "\u{1f5d1}\u{fe0f} Deleting message".into(),
        "telegram_forward" => "\u{2197}\u{fe0f} Forwarding message".into(),
        "telegram_react" => {
            let emoji = safe_str(args, "emoji");
            if emoji.is_empty() {
                "\u{1f44d} Reacting".into()
            } else {
                format!("\u{1f44d} Reacting: {}", truncate(&emoji, 10))
            }
        }
        "telegram_pin" => {
            let action = safe_str(args, "action");
            if action == "unpin" {
                "\u{1f4cc} Unpinning message".into()
            } else {
                "\u{1f4cc} Pinning message".into()
            }
        }
        "telegram_get_chat" => "\u{1f4ac} Getting chat info".into(),
        "telegram_get_file" => "\u{1f4e5} Downloading file".into(),

        // ── Browser ──────────────────────────────────────────────
        "browser" => {
            let action = safe_str(args, "action");
            let url = safe_str(args, "url");
            if !url.is_empty() {
                format!(
                    "\u{1f310} Browser {}: {}",
                    if action.is_empty() { "action" } else { &action },
                    truncate(&url, 60)
                )
            } else if !action.is_empty() {
                format!("\u{1f310} Browser: {action}")
            } else {
                "\u{1f310} Browser action".into()
            }
        }
        "browser_open" => {
            let url = safe_str(args, "url");
            if url.is_empty() {
                "\u{1f310} Opening browser".into()
            } else {
                format!("\u{1f310} Opening: {}", truncate(&url, MAX_ARG_DISPLAY_LEN))
            }
        }
        "screenshot" => "\u{1f4f8} Taking screenshot".into(),

        // ── HTTP ─────────────────────────────────────────────────
        "http_request" => {
            let method = safe_str(args, "method");
            let url = safe_str(args, "url");
            let method_display = if method.is_empty() {
                "GET".to_string()
            } else {
                method.to_uppercase()
            };
            if url.is_empty() {
                format!("\u{1f310} HTTP {method_display}")
            } else {
                // Show host+path only, strip query params to avoid leaking secrets.
                let safe_url = strip_query_params(&url);
                format!(
                    "\u{1f310} HTTP {}: {}",
                    method_display,
                    truncate(&safe_url, 60)
                )
            }
        }

        // ── Git ──────────────────────────────────────────────────
        "git_operations" => {
            let op = safe_str(args, "operation");
            if op.is_empty() {
                "\u{1f4e6} Git operation".into()
            } else {
                format!("\u{1f4e6} Git: {op}")
            }
        }

        // ── Delegate ─────────────────────────────────────────────
        "delegate" => {
            let agent = safe_str(args, "agent");
            if agent.is_empty() {
                "\u{1f916} Delegating task".into()
            } else {
                format!("\u{1f916} Delegating to: {agent}")
            }
        }

        // ── Cron / Schedule ──────────────────────────────────────
        "cron_add" | "cron_remove" | "cron_update" | "cron_list" | "cron_run" | "cron_runs" => {
            let suffix = name.strip_prefix("cron_").unwrap_or(name);
            format!("\u{23f0} Cron: {suffix}")
        }
        "schedule" => {
            let action = safe_str(args, "action");
            if action.is_empty() {
                "\u{23f0} Schedule".into()
            } else {
                format!("\u{23f0} Schedule: {action}")
            }
        }

        // ── Notifications ────────────────────────────────────────
        "pushover" => "\u{1f514} Sending notification".into(),

        // ── Composio ─────────────────────────────────────────────
        "composio" => {
            let action = safe_str(args, "action");
            let app = safe_str(args, "app");
            if !app.is_empty() {
                format!("\u{1f517} Composio {action}: {app}")
            } else if !action.is_empty() {
                format!("\u{1f517} Composio: {action}")
            } else {
                "\u{1f517} Composio action".into()
            }
        }

        // ── Management tools ─────────────────────────────────────
        "manage_tools" => {
            let action = safe_str(args, "action");
            if action.is_empty() {
                "\u{1f527} Managing tools".into()
            } else {
                format!("\u{1f527} Managing tools: {action}")
            }
        }
        "manage_hooks" => {
            let action = safe_str(args, "action");
            if action.is_empty() {
                "\u{1fa9d} Managing hooks".into()
            } else {
                format!("\u{1fa9d} Managing hooks: {action}")
            }
        }
        "model_routing_config" => {
            let action = safe_str(args, "action");
            if action.is_empty() {
                "\u{2699}\u{fe0f} Model routing".into()
            } else {
                format!("\u{2699}\u{fe0f} Model routing: {action}")
            }
        }
        "proxy_config" => {
            let action = safe_str(args, "action");
            if action.is_empty() {
                "\u{2699}\u{fe0f} Proxy config".into()
            } else {
                format!("\u{2699}\u{fe0f} Proxy config: {action}")
            }
        }

        // ── Hardware ─────────────────────────────────────────────
        "hardware_board_info" => "\u{1f4df} Board info".into(),
        "hardware_memory_read" => {
            let addr = safe_str(args, "address");
            if addr.is_empty() {
                "\u{1f4df} Reading hardware memory".into()
            } else {
                format!("\u{1f4df} Memory read: {addr}")
            }
        }
        "hardware_memory_map" => "\u{1f4df} Memory map".into(),

        // ── Fallback for unknown tools ───────────────────────────
        _ => {
            // Try to extract the first meaningful scalar arg for context.
            let hint = first_safe_scalar(args);
            if hint.is_empty() {
                format!("\u{1f527} {name}")
            } else {
                format!(
                    "\u{1f527} {}: {}",
                    name,
                    truncate(&hint, MAX_ARG_DISPLAY_LEN)
                )
            }
        }
    };

    truncate_rendered(&msg)
}

/// Render a user-defined template by substituting `{param_name}` placeholders.
///
/// Placeholders must match `{[a-zA-Z_][a-zA-Z0-9_]*}`. Unknown or missing
/// params are replaced with `?`. Values are sanitized and truncated.
fn render_template(template: &str, args: &Value) -> String {
    let mut result = String::with_capacity(template.len() + 32);
    let mut remaining = template;
    let mut substitutions = 0;

    while let Some(start) = remaining.find('{') {
        result.push_str(&remaining[..start]);

        if let Some(end) = remaining[start + 1..].find('}') {
            let param_name = &remaining[start + 1..start + 1 + end];

            if is_valid_placeholder(param_name) && substitutions < MAX_PLACEHOLDERS {
                let value = args
                    .get(param_name)
                    .and_then(|v| {
                        if v.is_string() {
                            v.as_str().map(String::from)
                        } else if v.is_number() || v.is_boolean() {
                            Some(v.to_string())
                        } else {
                            None
                        }
                    })
                    .unwrap_or_else(|| "?".into());

                let safe_value = sanitize_value(&value);
                result.push_str(&truncate(&safe_value, MAX_ARG_DISPLAY_LEN));
                substitutions += 1;
            } else {
                // Invalid placeholder or limit reached: preserve literal.
                result.push('{');
                result.push_str(param_name);
                result.push('}');
            }

            remaining = &remaining[start + 1 + end + 1..];
        } else {
            // No closing brace found: emit the rest as-is.
            result.push_str(&remaining[start..]);
            remaining = "";
        }
    }

    result.push_str(remaining);
    result
}

/// Check if a placeholder name is valid: `[a-zA-Z_][a-zA-Z0-9_]*`.
fn is_valid_placeholder(name: &str) -> bool {
    if name.is_empty() {
        return false;
    }
    let mut chars = name.chars();
    let first = chars.next().unwrap();
    if !first.is_ascii_alphabetic() && first != '_' {
        return false;
    }
    chars.all(|c| c.is_ascii_alphanumeric() || c == '_')
}

/// Extract a string value from a JSON object, returning empty string on miss.
/// Values are sanitized (control chars and newlines stripped).
fn safe_str(args: &Value, key: &str) -> String {
    args.get(key)
        .and_then(Value::as_str)
        .map(sanitize_value)
        .unwrap_or_default()
}

/// Extract the first scalar value from a JSON object for fallback display.
/// Skips keys that look sensitive.
fn first_safe_scalar(args: &Value) -> String {
    let obj = match args.as_object() {
        Some(o) => o,
        None => return String::new(),
    };

    for (key, value) in obj {
        if is_sensitive_key(key) {
            continue;
        }
        if let Some(s) = value.as_str() {
            if !s.is_empty() {
                return sanitize_value(s);
            }
        } else if value.is_number() || value.is_boolean() {
            return value.to_string();
        }
    }

    String::new()
}

/// Check if a key name suggests it contains sensitive data.
fn is_sensitive_key(key: &str) -> bool {
    let lower = key.to_ascii_lowercase();
    REDACTED_KEYS.iter().any(|&k| lower.contains(k))
}

/// Sanitize a value for display: strip control chars and newlines.
fn sanitize_value(value: &str) -> String {
    value
        .chars()
        .map(|c| {
            if c.is_control() || c == '\n' || c == '\r' {
                ' '
            } else {
                c
            }
        })
        .collect()
}

/// Truncate a string to `max_len` characters, appending `...` if truncated.
fn truncate(s: &str, max_len: usize) -> String {
    if s.chars().count() <= max_len {
        s.to_string()
    } else {
        let truncated: String = s.chars().take(max_len.saturating_sub(3)).collect();
        format!("{truncated}...")
    }
}

/// Strip query parameters from a URL to avoid leaking secrets.
fn strip_query_params(url: &str) -> String {
    if let Some(idx) = url.find('?') {
        url[..idx].to_string()
    } else {
        url.to_string()
    }
}

/// Truncate the final rendered message and append newline.
fn truncate_rendered(msg: &str) -> String {
    let safe = truncate(msg, MAX_RENDERED_LEN);
    format!("{safe}\n")
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    // ── Static tool templates ────────────────────────────────────

    #[test]
    fn shell_shows_command() {
        let args = json!({"command": "ls -la /tmp"});
        let result = format_tool_progress("shell", &args, None);
        assert!(result.contains("Running: ls -la /tmp"));
    }

    #[test]
    fn shell_without_command() {
        let result = format_tool_progress("shell", &json!({}), None);
        assert!(result.contains("Running command"));
    }

    #[test]
    fn file_read_shows_path() {
        let args = json!({"path": "/src/main.rs"});
        let result = format_tool_progress("file_read", &args, None);
        assert!(result.contains("Reading: /src/main.rs"));
    }

    #[test]
    fn file_write_shows_path() {
        let args = json!({"path": "/tmp/output.txt", "content": "secret data"});
        let result = format_tool_progress("file_write", &args, None);
        assert!(result.contains("Writing: /tmp/output.txt"));
        assert!(!result.contains("secret data"));
    }

    #[test]
    fn file_edit_shows_path() {
        let args = json!({"path": "src/lib.rs", "old_string": "foo", "new_string": "bar"});
        let result = format_tool_progress("file_edit", &args, None);
        assert!(result.contains("Editing: src/lib.rs"));
    }

    #[test]
    fn content_search_shows_pattern() {
        let args = json!({"pattern": "fn main", "path": "src/"});
        let result = format_tool_progress("content_search", &args, None);
        assert!(result.contains("Searching: fn main"));
    }

    #[test]
    fn glob_search_shows_pattern() {
        let args = json!({"pattern": "**/*.rs"});
        let result = format_tool_progress("glob_search", &args, None);
        assert!(result.contains("Glob: **/*.rs"));
    }

    #[test]
    fn web_search_shows_query() {
        let args = json!({"query": "rust async tutorial"});
        let result = format_tool_progress("web_search_tool", &args, None);
        assert!(result.contains("Searching: rust async tutorial"));
    }

    #[test]
    fn memory_store_shows_key() {
        let args = json!({"key": "user_lang", "content": "English"});
        let result = format_tool_progress("memory_store", &args, None);
        assert!(result.contains("Storing: user_lang"));
        assert!(!result.contains("English"));
    }

    #[test]
    fn memory_recall_shows_query() {
        let args = json!({"query": "preferred language"});
        let result = format_tool_progress("memory_recall", &args, None);
        assert!(result.contains("Recalling: preferred language"));
    }

    #[test]
    fn telegram_send_message() {
        let args = json!({"chat_id": "123", "text": "Hello there"});
        let result = format_tool_progress("telegram_send", &args, None);
        assert!(result.contains("Sending message"));
        assert!(!result.contains("Hello there"));
    }

    #[test]
    fn telegram_send_file() {
        let args = json!({"chat_id": "123", "file_path": "/tmp/doc.pdf"});
        let result = format_tool_progress("telegram_send", &args, None);
        assert!(result.contains("Sending file"));
    }

    #[test]
    fn telegram_edit_message() {
        let result = format_tool_progress("telegram_edit", &json!({}), None);
        assert!(result.contains("Editing message"));
    }

    #[test]
    fn telegram_delete_message() {
        let result = format_tool_progress("telegram_delete", &json!({}), None);
        assert!(result.contains("Deleting message"));
    }

    #[test]
    fn telegram_forward_message() {
        let result = format_tool_progress("telegram_forward", &json!({}), None);
        assert!(result.contains("Forwarding message"));
    }

    #[test]
    fn telegram_react_with_emoji() {
        let args = json!({"emoji": "\u{1f525}"});
        let result = format_tool_progress("telegram_react", &args, None);
        assert!(result.contains("Reacting: \u{1f525}"));
    }

    #[test]
    fn telegram_pin() {
        let args = json!({"action": "pin"});
        let result = format_tool_progress("telegram_pin", &args, None);
        assert!(result.contains("Pinning message"));
    }

    #[test]
    fn telegram_unpin() {
        let args = json!({"action": "unpin"});
        let result = format_tool_progress("telegram_pin", &args, None);
        assert!(result.contains("Unpinning message"));
    }

    #[test]
    fn browser_with_action_and_url() {
        let args = json!({"action": "open", "url": "https://example.com"});
        let result = format_tool_progress("browser", &args, None);
        assert!(result.contains("Browser open: https://example.com"));
    }

    #[test]
    fn browser_open_shows_url() {
        let args = json!({"url": "https://example.com/page"});
        let result = format_tool_progress("browser_open", &args, None);
        assert!(result.contains("Opening: https://example.com/page"));
    }

    #[test]
    fn http_request_shows_method_and_host() {
        let args = json!({"method": "POST", "url": "https://api.example.com/v1/data?key=secret"});
        let result = format_tool_progress("http_request", &args, None);
        assert!(result.contains("HTTP POST:"));
        assert!(result.contains("api.example.com"));
        assert!(!result.contains("key=secret"));
    }

    #[test]
    fn git_operations_shows_operation() {
        let args = json!({"operation": "status"});
        let result = format_tool_progress("git_operations", &args, None);
        assert!(result.contains("Git: status"));
    }

    #[test]
    fn delegate_shows_agent() {
        let args = json!({"agent": "research_agent", "prompt": "Find X"});
        let result = format_tool_progress("delegate", &args, None);
        assert!(result.contains("Delegating to: research_agent"));
    }

    #[test]
    fn cron_tools() {
        let result = format_tool_progress("cron_add", &json!({}), None);
        assert!(result.contains("Cron: add"));

        let result = format_tool_progress("cron_remove", &json!({}), None);
        assert!(result.contains("Cron: remove"));
    }

    #[test]
    fn screenshot_tool() {
        let result = format_tool_progress("screenshot", &json!({}), None);
        assert!(result.contains("Taking screenshot"));
    }

    #[test]
    fn pushover_tool() {
        let result = format_tool_progress("pushover", &json!({}), None);
        assert!(result.contains("Sending notification"));
    }

    #[test]
    fn manage_tools_shows_action() {
        let args = json!({"action": "list"});
        let result = format_tool_progress("manage_tools", &args, None);
        assert!(result.contains("Managing tools: list"));
    }

    #[test]
    fn manage_hooks_shows_action() {
        let args = json!({"action": "add"});
        let result = format_tool_progress("manage_hooks", &args, None);
        assert!(result.contains("Managing hooks: add"));
    }

    // ── Dynamic tool templates ───────────────────────────────────

    #[test]
    fn dynamic_template_substitution() {
        let args = json!({"server": "production", "branch": "main"});
        let tpl = "\u{1f680} Deploying {branch} to {server}";
        let result = format_tool_progress("my_deploy", &args, Some(tpl));
        assert!(result.contains("Deploying main to production"));
    }

    #[test]
    fn dynamic_template_missing_param() {
        let args = json!({"server": "prod"});
        let tpl = "\u{1f680} Deploying {branch} to {server}";
        let result = format_tool_progress("my_deploy", &args, Some(tpl));
        assert!(result.contains("Deploying ? to prod"));
    }

    #[test]
    fn dynamic_template_no_placeholders() {
        let result = format_tool_progress("my_tool", &json!({}), Some("Running custom task"));
        assert!(result.contains("Running custom task"));
    }

    #[test]
    fn dynamic_template_numeric_value() {
        let args = json!({"count": 42});
        let result = format_tool_progress("counter", &args, Some("Processing {count} items"));
        assert!(result.contains("Processing 42 items"));
    }

    // ── Redaction ────────────────────────────────────────────────

    #[test]
    fn fallback_redacts_sensitive_keys() {
        let args = json!({"api_key": "sk-secret-value", "name": "safe_value"});
        let result = format_tool_progress("unknown_tool", &args, None);
        assert!(!result.contains("sk-secret-value"));
        assert!(result.contains("safe_value"));
    }

    #[test]
    fn fallback_redacts_token_key() {
        let args = json!({"token": "abc123", "action": "list"});
        let result = format_tool_progress("unknown_tool", &args, None);
        assert!(!result.contains("abc123"));
    }

    // ── Truncation ───────────────────────────────────────────────

    #[test]
    fn long_command_truncated() {
        let long_cmd = "a".repeat(200);
        let args = json!({"command": long_cmd});
        let result = format_tool_progress("shell", &args, None);
        assert!(result.len() < 250);
        assert!(result.contains("..."));
    }

    #[test]
    fn rendered_message_capped() {
        let long_tpl = "X".repeat(300);
        let result = format_tool_progress("tool", &json!({}), Some(&long_tpl));
        // MAX_RENDERED_LEN (220) + "..." (3) + "\n" (1)
        assert!(result.chars().count() <= MAX_RENDERED_LEN + 4);
    }

    // ── Sanitization ─────────────────────────────────────────────

    #[test]
    fn newlines_stripped_from_values() {
        let args = json!({"command": "echo\nhello\nworld"});
        let result = format_tool_progress("shell", &args, None);
        assert!(!result.contains('\n') || result.ends_with('\n'));
        // The value part should not have embedded newlines.
        let without_trailing = result.trim_end_matches('\n');
        assert!(!without_trailing.contains('\n'));
    }

    #[test]
    fn control_chars_stripped() {
        let args = json!({"command": "echo \x00\x01\x02 hello"});
        let result = format_tool_progress("shell", &args, None);
        assert!(!result.contains('\x00'));
        assert!(!result.contains('\x01'));
    }

    // ── URL query param stripping ────────────────────────────────

    #[test]
    fn http_request_strips_query_params() {
        let args = json!({"url": "https://api.example.com/v1?token=secret&key=val"});
        let result = format_tool_progress("http_request", &args, None);
        assert!(!result.contains("token=secret"));
        assert!(!result.contains("key=val"));
        assert!(result.contains("api.example.com/v1"));
    }

    // ── Malformed args ───────────────────────────────────────────

    #[test]
    fn empty_args() {
        let result = format_tool_progress("file_read", &json!({}), None);
        assert!(result.contains("Reading file"));
    }

    #[test]
    fn null_args() {
        let result = format_tool_progress("shell", &Value::Null, None);
        assert!(result.contains("Running command"));
    }

    #[test]
    fn array_args() {
        let result = format_tool_progress("shell", &json!([1, 2, 3]), None);
        assert!(result.contains("Running command"));
    }

    // ── Unknown tool fallback ────────────────────────────────────

    #[test]
    fn unknown_tool_shows_name() {
        let result = format_tool_progress("custom_xyz", &json!({}), None);
        assert!(result.contains("custom_xyz"));
    }

    #[test]
    fn unknown_tool_shows_first_scalar() {
        let args = json!({"target": "staging", "count": 5});
        let result = format_tool_progress("custom_xyz", &args, None);
        assert!(result.contains("custom_xyz"));
        // Should show at least one value.
        assert!(result.contains("staging") || result.contains('5'));
    }

    // ── Placeholder validation ───────────────────────────────────

    #[test]
    fn valid_placeholders() {
        assert!(is_valid_placeholder("name"));
        assert!(is_valid_placeholder("_private"));
        assert!(is_valid_placeholder("param_1"));
        assert!(is_valid_placeholder("A"));
    }

    #[test]
    fn invalid_placeholders() {
        assert!(!is_valid_placeholder(""));
        assert!(!is_valid_placeholder("1start"));
        assert!(!is_valid_placeholder("has space"));
        assert!(!is_valid_placeholder("has-dash"));
    }

    // ── All results end with newline ─────────────────────────────

    #[test]
    fn all_results_end_with_newline() {
        let tools = [
            "shell",
            "file_read",
            "file_write",
            "file_edit",
            "content_search",
            "glob_search",
            "web_search_tool",
            "memory_store",
            "memory_recall",
            "telegram_send",
            "telegram_edit",
            "browser",
            "http_request",
            "git_operations",
            "delegate",
            "cron_add",
            "screenshot",
            "pushover",
            "manage_tools",
            "unknown_tool",
        ];

        for tool in tools {
            let result = format_tool_progress(tool, &json!({}), None);
            assert!(
                result.ends_with('\n'),
                "Tool '{tool}' result does not end with newline: {result:?}"
            );
        }
    }
}

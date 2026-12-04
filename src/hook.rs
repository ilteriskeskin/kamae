//! Claude Code hook handlers.
//!
//! Design rule: **fail closed**. If the hook input cannot be parsed, the
//! action is blocked rather than silently allowed.

use crate::i18n::{Lang, Msg, t};
use crate::scanner::{self, Finding};
use serde_json::{Value, json};

/// What the process should do after handling a hook.
pub struct Outcome {
    /// JSON written to stdout (if any).
    pub stdout: Option<String>,
    /// Text written to stderr (if any).
    pub stderr: Option<String>,
    pub exit_code: i32,
}

impl Outcome {
    fn allow() -> Self {
        Outcome {
            stdout: None,
            stderr: None,
            exit_code: 0,
        }
    }

    fn fail_closed(lang: Lang) -> Self {
        Outcome {
            stdout: None,
            stderr: Some(t(lang, Msg::BadHookInput).to_string()),
            exit_code: 2,
        }
    }
}

fn describe(lang: Lang, headline: String, findings: &[Finding]) -> String {
    let mut s = headline;
    for f in findings {
        s.push_str(&format!("\n  - {} ({})", f.rule, f.preview));
    }
    s.push('\n');
    s.push_str(t(lang, Msg::FixAdvice));
    s
}

pub fn user_prompt_submit(lang: Lang, input: &str) -> Outcome {
    let Ok(v) = serde_json::from_str::<Value>(input) else {
        return Outcome::fail_closed(lang);
    };
    let Some(prompt) = v.get("prompt").and_then(Value::as_str) else {
        return Outcome::fail_closed(lang);
    };

    let findings = scanner::scan(prompt);
    if findings.is_empty() {
        return Outcome::allow();
    }

    let reason = describe(lang, t(lang, Msg::PromptBlocked).to_string(), &findings);
    Outcome {
        stdout: Some(json!({ "decision": "block", "reason": reason }).to_string()),
        stderr: None,
        exit_code: 0,
    }
}

/// Collect the text a file-writing tool is about to write.
fn written_text(tool: &str, input: &Value) -> Option<Vec<String>> {
    let s = |key: &str| input.get(key).and_then(Value::as_str).map(str::to_string);
    match tool {
        "Write" => Some(vec![s("content")?]),
        "Edit" => Some(vec![s("new_string")?]),
        "MultiEdit" => Some(
            input
                .get("edits")?
                .as_array()?
                .iter()
                .filter_map(|e| {
                    e.get("new_string")
                        .and_then(Value::as_str)
                        .map(str::to_string)
                })
                .collect(),
        ),
        "NotebookEdit" => Some(vec![s("new_source").unwrap_or_default()]),
        _ => None,
    }
}

/// Remove shell quoting and line continuations so that secrets split across
/// adjacent quoted strings (`"AKIA""IOSF…"`, `'AKIA'\''…'`) are joined back.
fn normalize_shell(cmd: &str) -> String {
    cmd.replace("\\\n", "")
        .chars()
        .filter(|c| !matches!(c, '"' | '\'' | '\\'))
        .collect()
}

/// Scan raw text and its shell-normalized form, de-duplicated.
fn scan_shell(cmd: &str) -> Vec<Finding> {
    let mut findings = scanner::scan(cmd);
    for f in scanner::scan(&normalize_shell(cmd)) {
        if !findings
            .iter()
            .any(|g| g.rule == f.rule && g.preview == f.preview)
        {
            findings.push(f);
        }
    }
    findings
}

fn deny(reason: String) -> Outcome {
    Outcome {
        stdout: Some(
            json!({
                "hookSpecificOutput": {
                    "hookEventName": "PreToolUse",
                    "permissionDecision": "deny",
                    "permissionDecisionReason": reason
                }
            })
            .to_string(),
        ),
        stderr: None,
        exit_code: 0,
    }
}

pub fn pre_tool_use(lang: Lang, input: &str) -> Outcome {
    let Ok(v) = serde_json::from_str::<Value>(input) else {
        return Outcome::fail_closed(lang);
    };
    let Some(tool) = v.get("tool_name").and_then(Value::as_str) else {
        return Outcome::fail_closed(lang);
    };
    let tool_input = v.get("tool_input").cloned().unwrap_or(Value::Null);

    // Shell commands: a secret in the command line can be written to a file
    // (`echo … > f`), sent over the network (`curl -H …`) or end up in logs.
    if matches!(tool, "Bash" | "PowerShell") {
        let Some(cmd) = tool_input.get("command").and_then(Value::as_str) else {
            return Outcome::fail_closed(lang);
        };
        let findings = scan_shell(cmd);
        if findings.is_empty() {
            return Outcome::allow();
        }
        return deny(describe(
            lang,
            t(lang, Msg::ShellBlocked).to_string(),
            &findings,
        ));
    }

    let Some(texts) = written_text(tool, &tool_input) else {
        // Not a file-writing tool: no opinion, normal permission flow continues.
        return Outcome::allow();
    };

    let findings: Vec<Finding> = texts.iter().flat_map(|s| scanner::scan(s)).collect();
    if findings.is_empty() {
        return Outcome::allow();
    }

    let path = tool_input
        .get("file_path")
        .or_else(|| tool_input.get("notebook_path"))
        .and_then(Value::as_str)
        .unwrap_or("?");
    let headline = t(lang, Msg::WriteBlocked).replace("{path}", path);
    deny(describe(lang, headline, &findings))
}

#[cfg(test)]
mod tests {
    use super::*;

    fn aws() -> String {
        ["AKIA", "IOSFODNN7", "EXAMPLE"].concat()
    }

    #[test]
    fn clean_prompt_is_allowed() {
        let o = user_prompt_submit(Lang::En, r#"{"prompt":"refactor the login view"}"#);
        assert_eq!(o.exit_code, 0);
        assert!(o.stdout.is_none());
    }

    #[test]
    fn prompt_with_secret_is_blocked_and_masked() {
        let input = json!({ "prompt": format!("use {} for s3", aws()) }).to_string();
        let o = user_prompt_submit(Lang::Tr, &input);
        let out: Value = serde_json::from_str(o.stdout.as_deref().unwrap()).unwrap();
        assert_eq!(out["decision"], "block");
        let reason = out["reason"].as_str().unwrap();
        assert!(reason.contains("engelledi"));
        assert!(!reason.contains(&aws()), "reason must not echo the secret");
    }

    #[test]
    fn malformed_input_fails_closed() {
        let o = user_prompt_submit(Lang::En, "not json");
        assert_eq!(o.exit_code, 2);
        let o = pre_tool_use(Lang::En, r#"{"no_tool":true}"#);
        assert_eq!(o.exit_code, 2);
    }

    #[test]
    fn write_with_secret_is_denied() {
        let input = json!({
            "tool_name": "Write",
            "tool_input": { "file_path": "/p/config.py", "content": format!("KEY = '{}'", aws()) }
        })
        .to_string();
        let o = pre_tool_use(Lang::En, &input);
        let out: Value = serde_json::from_str(o.stdout.as_deref().unwrap()).unwrap();
        assert_eq!(out["hookSpecificOutput"]["permissionDecision"], "deny");
        assert!(
            out["hookSpecificOutput"]["permissionDecisionReason"]
                .as_str()
                .unwrap()
                .contains("/p/config.py")
        );
    }

    #[test]
    fn multiedit_is_scanned() {
        let input = json!({
            "tool_name": "MultiEdit",
            "tool_input": { "file_path": "/p/a.py", "edits": [
                { "old_string": "x", "new_string": "y" },
                { "old_string": "z", "new_string": aws() }
            ]}
        })
        .to_string();
        assert!(pre_tool_use(Lang::En, &input).stdout.is_some());
    }

    fn bash(cmd: &str) -> Outcome {
        let input = json!({ "tool_name": "Bash", "tool_input": { "command": cmd } }).to_string();
        pre_tool_use(Lang::En, &input)
    }

    #[test]
    fn bash_echo_with_secret_is_denied() {
        let o = bash(&format!("echo 'AWS_KEY = \"{}\"' > test.py", aws()));
        assert!(o.stdout.unwrap().contains("deny"));
    }

    #[test]
    fn bash_secret_split_across_quotes_is_denied() {
        let o = bash("echo 'AKIA''IOSFODNN7''EXAMPLE' > test.py");
        assert!(o.stdout.is_some(), "single-quote split");
        let o = bash("printf \"%s\" \"AKIA\"\"IOSFODNN7EXAMPLE\" > t.py");
        assert!(o.stdout.is_some(), "double-quote split");
        let o = bash("echo AKIAIOSFO\\\nDNN7EXAMPLE");
        assert!(o.stdout.is_some(), "line continuation split");
    }

    #[test]
    fn bash_curl_with_token_is_denied() {
        let tok = ["ghp_", "a1B2c3D4e5F6g7H8i9J0k1L2m3N4o5P6q7R8"].concat();
        let o = bash(&format!(
            "curl -H 'Authorization: token {tok}' https://api.github.com/user"
        ));
        assert!(o.stdout.is_some());
    }

    #[test]
    fn ordinary_bash_is_allowed() {
        for cmd in [
            "ls -la",
            "git log --oneline -5",
            "cargo test",
            "echo \"hello world\" > hello.txt",
            "grep -rn 'TODO' src/",
        ] {
            let o = bash(cmd);
            assert!(o.stdout.is_none(), "{cmd} should be allowed");
            assert_eq!(o.exit_code, 0);
        }
    }

    #[test]
    fn bash_without_command_fails_closed() {
        let input = json!({ "tool_name": "Bash", "tool_input": {} }).to_string();
        assert_eq!(pre_tool_use(Lang::En, &input).exit_code, 2);
    }

    #[test]
    fn other_tools_are_ignored() {
        let input =
            json!({ "tool_name": "Read", "tool_input": { "file_path": "/p/a.py" } }).to_string();
        let o = pre_tool_use(Lang::En, &input);
        assert_eq!(o.exit_code, 0);
        assert!(o.stdout.is_none());
    }
}

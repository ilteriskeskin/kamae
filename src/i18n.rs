//! English / Turkish messages.
//!
//! Language is chosen in this order: `--lang` flag, `language` in
//! `~/.config/kamae/config.toml`, `KAMAE_LANG`, `LANG`, then English.

use std::path::PathBuf;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Lang {
    En,
    Tr,
}

impl Lang {
    pub fn parse(s: &str) -> Option<Lang> {
        let s = s.trim().trim_matches('"').to_ascii_lowercase();
        if s.starts_with("tr") {
            Some(Lang::Tr)
        } else if s.starts_with("en") {
            Some(Lang::En)
        } else {
            None
        }
    }

    pub fn detect(flag: Option<&str>) -> Lang {
        if let Some(l) = flag.and_then(Lang::parse) {
            return l;
        }
        if let Some(l) = config_language() {
            return l;
        }
        for var in ["KAMAE_LANG", "LANG"] {
            if let Some(l) = std::env::var(var).ok().as_deref().and_then(Lang::parse) {
                return l;
            }
        }
        Lang::En
    }
}

fn config_path() -> Option<PathBuf> {
    if let Ok(dir) = std::env::var("XDG_CONFIG_HOME")
        && !dir.is_empty()
    {
        return Some(PathBuf::from(dir).join("kamae/config.toml"));
    }
    std::env::var("HOME")
        .ok()
        .map(|h| PathBuf::from(h).join(".config/kamae/config.toml"))
}

/// Minimal reader for `language = "tr"`; avoids pulling in a TOML parser.
fn config_language() -> Option<Lang> {
    let text = std::fs::read_to_string(config_path()?).ok()?;
    text.lines().find_map(|line| {
        let line = line.split('#').next()?.trim();
        let (key, value) = line.split_once('=')?;
        (key.trim() == "language")
            .then(|| Lang::parse(value))
            .flatten()
    })
}

#[derive(Debug, Clone, Copy)]
pub enum Msg {
    PromptBlocked,
    WriteBlocked,
    ShellBlocked,
    FixAdvice,
    ScanClean,
    ScanFound,
    BadHookInput,
    UnknownCommand,
    Usage,
}

pub fn t(lang: Lang, msg: Msg) -> &'static str {
    use Lang::*;
    use Msg::*;
    match (lang, msg) {
        (En, PromptBlocked) => "kamae blocked this prompt: it seems to contain a secret.",
        (Tr, PromptBlocked) => "kamae bu prompt'u engelledi: içinde bir secret var gibi görünüyor.",

        (En, WriteBlocked) => "kamae blocked writing a secret to {path}.",
        (Tr, WriteBlocked) => "kamae, {path} dosyasına secret yazılmasını engelledi.",

        (En, ShellBlocked) => "kamae blocked a shell command that contains a secret.",
        (Tr, ShellBlocked) => "kamae, içinde secret olan bir shell komutunu engelledi.",

        (En, FixAdvice) => {
            "Remove the secret and try again. Keep secrets in environment variables or a secrets manager, and refer to them by name."
        }
        (Tr, FixAdvice) => {
            "Secret'ı çıkarıp tekrar dene. Secret'ları ortam değişkenlerinde ya da bir secret yöneticisinde tut, onlara isimleriyle referans ver."
        }

        (En, ScanClean) => "No secrets found.",
        (Tr, ScanClean) => "Secret bulunamadı.",

        (En, ScanFound) => "{n} possible secret(s) found:",
        (Tr, ScanFound) => "{n} olası secret bulundu:",

        (En, BadHookInput) => {
            "kamae could not read the hook input, so the action was blocked to stay safe."
        }
        (Tr, BadHookInput) => {
            "kamae hook girdisini okuyamadı, güvenli tarafta kalmak için işlem engellendi."
        }

        (En, UnknownCommand) => "Unknown command: {cmd}",
        (Tr, UnknownCommand) => "Bilinmeyen komut: {cmd}",

        (En, Usage) => USAGE_EN,
        (Tr, Usage) => USAGE_TR,
    }
}

const USAGE_EN: &str = "\
kamae — security hardening layer for Claude Code

Usage:
  kamae [--lang en|tr] <command>

Commands:
  scan [TEXT]               Scan TEXT (or stdin) for secrets. Exit code 1 if found.
  hook user-prompt-submit   Claude Code UserPromptSubmit hook (reads JSON on stdin)
  hook pre-tool-use         Claude Code PreToolUse hook (reads JSON on stdin)
  version                   Print version
  help                      Show this help
";

const USAGE_TR: &str = "\
kamae — Claude Code için güvenlik sıkılaştırma katmanı

Kullanım:
  kamae [--lang en|tr] <komut>

Komutlar:
  scan [METİN]              METNİ (ya da stdin'i) secret için tarar. Bulursa çıkış kodu 1.
  hook user-prompt-submit   Claude Code UserPromptSubmit hook'u (stdin'den JSON okur)
  hook pre-tool-use         Claude Code PreToolUse hook'u (stdin'den JSON okur)
  version                   Sürümü gösterir
  help                      Bu yardımı gösterir
";

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_language_codes() {
        assert_eq!(Lang::parse("tr_TR.UTF-8"), Some(Lang::Tr));
        assert_eq!(Lang::parse("\"en\""), Some(Lang::En));
        assert_eq!(Lang::parse("de_DE.UTF-8"), None);
    }

    #[test]
    fn flag_wins() {
        assert_eq!(Lang::detect(Some("tr")), Lang::Tr);
    }
}

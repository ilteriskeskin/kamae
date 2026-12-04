mod hook;
mod i18n;
mod scanner;

use i18n::{Lang, Msg, t};
use std::io::{Read, Write};
use std::process::ExitCode;

/// Hook input larger than this is refused (fail closed) instead of read
/// without limit.
const MAX_STDIN: u64 = 16 * 1024 * 1024;

fn read_stdin() -> Option<String> {
    let mut buf = String::new();
    std::io::stdin()
        .take(MAX_STDIN + 1)
        .read_to_string(&mut buf)
        .ok()?;
    (buf.len() as u64 <= MAX_STDIN).then_some(buf)
}

fn emit(outcome: hook::Outcome) -> ExitCode {
    if let Some(out) = outcome.stdout {
        let _ = writeln!(std::io::stdout(), "{out}");
    }
    if let Some(err) = outcome.stderr {
        let _ = writeln!(std::io::stderr(), "{err}");
    }
    ExitCode::from(outcome.exit_code as u8)
}

fn main() -> ExitCode {
    let mut args: Vec<String> = std::env::args().skip(1).collect();

    // Extract --lang VALUE / --lang=VALUE from anywhere in the arguments.
    let mut lang_flag: Option<String> = None;
    let mut i = 0;
    while i < args.len() {
        if let Some(v) = args[i].strip_prefix("--lang=") {
            lang_flag = Some(v.to_string());
            args.remove(i);
        } else if args[i] == "--lang" && i + 1 < args.len() {
            lang_flag = Some(args.remove(i + 1));
            args.remove(i);
        } else {
            i += 1;
        }
    }
    let lang = Lang::detect(lang_flag.as_deref());

    let cmd: Vec<&str> = args.iter().map(String::as_str).collect();
    match cmd.as_slice() {
        [] | ["help"] | ["--help"] | ["-h"] => {
            print!("{}", t(lang, Msg::Usage));
            ExitCode::SUCCESS
        }
        ["version"] | ["--version"] | ["-V"] => {
            println!("kamae {}", env!("CARGO_PKG_VERSION"));
            ExitCode::SUCCESS
        }
        ["scan", rest @ ..] => {
            let text = if rest.is_empty() {
                match read_stdin() {
                    Some(s) => s,
                    None => return ExitCode::from(2),
                }
            } else {
                rest.join(" ")
            };
            let findings = scanner::scan(&text);
            if findings.is_empty() {
                println!("{}", t(lang, Msg::ScanClean));
                ExitCode::SUCCESS
            } else {
                println!(
                    "{}",
                    t(lang, Msg::ScanFound).replace("{n}", &findings.len().to_string())
                );
                for f in &findings {
                    println!("  - {} ({})", f.rule, f.preview);
                }
                ExitCode::from(1)
            }
        }
        ["hook", event] => {
            let Some(input) = read_stdin() else {
                return emit(hook::Outcome {
                    stdout: None,
                    stderr: Some(t(lang, Msg::BadHookInput).to_string()),
                    exit_code: 2,
                });
            };
            match *event {
                "user-prompt-submit" => emit(hook::user_prompt_submit(lang, &input)),
                "pre-tool-use" => emit(hook::pre_tool_use(lang, &input)),
                other => {
                    eprintln!("{}", t(lang, Msg::UnknownCommand).replace("{cmd}", other));
                    // Unknown hook event: fail closed.
                    ExitCode::from(2)
                }
            }
        }
        [other, ..] => {
            eprintln!("{}", t(lang, Msg::UnknownCommand).replace("{cmd}", other));
            eprint!("{}", t(lang, Msg::Usage));
            ExitCode::from(64)
        }
    }
}

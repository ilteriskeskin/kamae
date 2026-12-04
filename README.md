# kamae

**English** | [Türkçe](README.tr.md)

> A security hardening layer for Claude Code. One command to lock down secrets, sensitive files and network access — without changing how you use Claude Code.

> **Status:** Pre-alpha, under active development. No release yet. See [Progress](#progress) for what already works.

`kamae` (構え) is the ready stance in Japanese martial arts: calm, balanced and guarded before anything happens. That is the idea of this project.

---

## Demo

![kamae demo: a prompt and a shell command containing a secret are blocked, an ordinary command passes](docs/demo/demo-en.svg)

<sub>Recorded from real runs of the `kamae` binary, feeding it the same JSON that Claude Code sends to hooks. Only the typing is simulated. To re-create it: [`docs/demo/record.sh`](docs/demo/record.sh).</sub>

In a Claude Code session, with `kamae` hooks installed:

```text
> use this key: AKIAIOSFODNN7EXAMPLE

⏺ UserPromptSubmit operation blocked by hook:
  kamae blocked this prompt: it seems to contain a secret.
    - aws-access-key-id (AKIA…(20))
  Remove the secret and try again. Keep secrets in environment variables
  or a secrets manager, and refer to them by name.
```

When the agent tries to write a secret through the shell, even split across quotes:

```text
$ echo 'AKIA''IOSFODNN7EXAMPLE' > test.py
Not run · permission denied
│ Reason: kamae blocked a shell command that contains a secret.
│   - aws-access-key-id (AKIA…(20))
```

The scanner also works on its own:

```text
$ kamae scan "postgres://app:Sup3rS3cretPw@db.internal:5432/app"
1 possible secret(s) found:
  - connection-string-password (Sup3…(13))
```

Secrets are never printed in full — only a masked preview.

---

## Why

Claude Code already ships with strong security building blocks: a shell sandbox, permission rules, and hooks. But most of them are **off by default** or easy to misconfigure:

- The sandbox is disabled by default.
- Even with the sandbox on, reads are not restricted by default — `~/.ssh` and `~/.aws/credentials` stay readable.
- Sandbox rules and file-tool permission rules are separate. Blocking a path in one does not block it in the other.
- Nothing stops you from accidentally pasting an API key into a prompt.

`kamae` turns these scattered settings into one strict, tested profile, and adds the protections Claude Code does not have.

`kamae` works **with your existing Claude Code and your own subscription**. It does not replace Claude Code, it does not need an API key, and it never touches your Claude credentials.

---

## How it works

`kamae` has two layers.

### 1. Hard layer — settings profile

Uses Claude Code's own enforcement mechanisms (the permission system and the sandbox), written into your `settings.json`:

- Sandbox enabled; unsandboxed commands disabled.
- Sensitive paths (`~/.ssh`, `~/.aws`, `~/.gnupg`, `.env*`, …) denied for **both** shell commands (sandbox) and file tools (permission rules).
- Network allowlist starts empty. You add only the domains you need.

### 2. Smart layer — hooks + scanner

Hooks call a single, fast Rust binary for checks that Claude Code does not do itself:

| Hook | What it does |
|---|---|
| `UserPromptSubmit` | Blocks prompts that contain secrets (AWS, GitHub, Stripe, `sk-…` keys, private keys, JWTs, high-entropy strings) and tells you which rule matched. |
| `PreToolUse` (Write/Edit) | Stops the agent from writing secrets into files. |
| `PreToolUse` (Bash) | Blocks shell commands that contain a secret (`echo … > file`, `curl -H "Authorization: …"`), including secrets split across quotes like `'AKIA''…'`. Warnings for risky patterns such as `curl … \| sh` are planned; the sandbox is the real protection there. |
| `PostToolUse` | Writes every agent action to a local audit log (JSONL, `0600`). Never sent anywhere. |
| `SessionStart` | Checks that the profile is still active and warns if the sandbox was turned off. |

---

## Progress

| Part | Status |
|---|---|
| Secret scanner (patterns + entropy, masked output) | ✅ Working, tested |
| `UserPromptSubmit` hook | ✅ Working, tested |
| `PreToolUse` hook for Write / Edit / MultiEdit / NotebookEdit | ✅ Working, tested |
| English / Turkish messages | ✅ Working |
| `PreToolUse` hook for Bash: block commands containing secrets | ✅ Working, tested |
| `PreToolUse` warnings for risky Bash patterns | ⏳ Planned |
| Audit log (`PostToolUse`) | ⏳ Planned |
| `SessionStart` profile check | ⏳ Planned |
| `install` / `doctor` / `log` commands | ⏳ Planned |
| Claude Code plugin package | ⏳ Planned |

## Try it (development build)

```bash
cargo build --release
./target/release/kamae scan "my key is AKIA..."
./target/release/kamae --lang tr help
```

To use the hooks today, put the `kamae` binary on your `PATH` and add the hook entries from [`docs/claude-settings.example.json`](docs/claude-settings.example.json) to `~/.claude/settings.json`. `kamae install` will do this for you once it is ready.

**Where it works:** tested with Claude Code in the terminal and in local sessions of the Claude desktop app. Cloud and SSH sessions do not read the settings and the binary on your own machine, so `kamae` is not active there unless it is installed in that environment too.

Hooks **fail closed**: if `kamae` cannot read the hook input, the action is blocked instead of silently allowed.

## Planned commands

```bash
kamae install      # write the hardened profile and install hooks
kamae doctor       # audit your current Claude Code setup and report gaps
kamae scan <text>  # run the secret scanner manually
kamae log          # view the local audit log
```

`kamae doctor` is useful on its own: it shows which files and network paths your current setup leaves open to the agent.

---

## Threat model (v1)

### In scope

- **Secret leakage through prompts** — secrets pasted or typed into a prompt.
- **Secrets written into code** by the agent.
- **Reading sensitive files** (credentials, keys, `.env`) by the agent.
- **Unwanted network egress** from shell commands.
- **Visibility** — a local record of what the agent did.

### Out of scope (see backlog)

- **Unknown secret formats.** Pattern and entropy checks will miss some secrets. Detection rates are published in the test report.
- **Encoded or computed secrets in shell commands.** A secret that is base64/hex encoded, or assembled at runtime from variables, is not visible in the command text.
- **Sandbox escapes.** `kamae` relies on Claude Code's sandbox (Seatbelt on macOS, bubblewrap on Linux). A bug in those is not something `kamae` can prevent in v1.
- **A malicious local user.** On their own machine, a user can edit settings and disable hooks. A local tool cannot prevent this.

### Honesty rules

- We do not claim "secrets never reach the model". We claim exactly what the test report shows.
- Hooks are best-effort. Hard guarantees come from the settings profile (permission system + sandbox), not from hooks.
- `kamae` makes **no network requests** and has **no telemetry**. This is verified by tests.

---

## Language support

`kamae` speaks **English** and **Turkish**. All messages, warnings and reports are available in both.

Language is selected in this order:

1. `--lang en` / `--lang tr` flag
2. `language = "tr"` in `~/.config/kamae/config.toml`
3. The `KAMAE_LANG` environment variable
4. The `LANG` environment variable
5. English as the default

Contributions for other languages are welcome.

---

## Backlog

Planned work after v1, roughly in order.

### v2 — Better detection
- [ ] **Honeytokens:** place realistic fake credentials in common locations (`~/.aws/credentials`, …). If one ever appears in a prompt, tool output or network traffic, that is a confirmed leak — whatever the format.
- [ ] **Context-based secret detection:** flag high-entropy values assigned to names like `token`, `secret`, `password`, `api_key`, even in unknown formats.
- [ ] **Known-safe allowlist:** skip UUIDs, git hashes and checksums to reduce false positives.
- [ ] Published detection-rate report with a bypass test corpus (`.e""nv`, base64-encoded keys, split strings, …).

### v3 — Isolation mode
- [ ] Run Claude Code itself inside a stronger boundary: rootless Podman container or a separate user account on Linux, a lightweight VM (e.g. Lima) on macOS.
- [ ] Optional microVM mode (e.g. Firecracker) on Linux.
- [ ] Sandbox-escape detection: alert when a honeytoken that the sandbox should block is read.
- [ ] Goal: "if the sandbox is broken, damage stays contained and we notice" — not "escapes are impossible".

### v4 — Team / company mode
- [ ] Ship the profile as Claude Code **managed policy settings**, so users cannot override it (`allowManagedHooksOnly`).
- [ ] Central audit log export (e.g. to a SIEM).
- [ ] Tamper-evident log: entries linked with a hash chain, so deleted or edited entries are detectable.

### Malicious content (prompt injection)
- [ ] Detect suspicious instructions in cloned repos, fetched web pages and dependencies.
- [ ] Combine with the empty network allowlist and honeytokens to catch exfiltration attempts.

### Other ideas
- [ ] More languages for messages and reports.
- [ ] Rule packs for specific stacks (cloud providers, payment providers, CI systems).
- [ ] `kamae doctor --json` for CI checks.

---

## Security

Found a way around `kamae`, or a bug that could expose a secret? Please report it privately — see [SECURITY.md](SECURITY.md).

## Disclaimer

`kamae` is an independent project. It is not affiliated with or endorsed by Anthropic.

## License

[GPL-3.0](LICENSE)

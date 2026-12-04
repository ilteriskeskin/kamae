#!/usr/bin/env bash
# Scripted demo: every command below really runs; only the typing is simulated.
cd "$(dirname "$0")"
G=$'\e[32m'; C=$'\e[90m'; B=$'\e[1m'; R=$'\e[0m'
say()  { printf "%s# %s%s\n" "$C" "$1" "$R"; sleep 0.6; }
run()  { printf "%s\$%s " "$G" "$R"; for ((i=0;i<${#1};i++)); do printf "%s" "${1:i:1}"; sleep 0.025; done; printf "\n"; sleep 0.3; eval "$1"; printf "\n"; sleep 1.6; }
clear
printf "%skamae%s — %s\n\n" "$B" "$R" "$TITLE"; sleep 1
say "$S1"; run "kamae scan \"$K1\""
say "$S2"; run "kamae hook user-prompt-submit < prompt.json | jq -r .reason"
say "$S3"; run "cat agent-shell-call.json"
run "kamae hook pre-tool-use < agent-shell-call.json | jq -r .hookSpecificOutput.permissionDecisionReason"
say "$S4"; run "kamae hook pre-tool-use < agent-normal-call.json && echo $OK"
sleep 1.5

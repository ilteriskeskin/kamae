#!/usr/bin/env bash
# Re-creates docs/demo/demo-{en,tr}.svg from real runs of the kamae binary.
# Requires: kamae on PATH, jq, asciinema (2.x), svg-term-cli (npm).
set -euo pipefail
cd "$(dirname "$0")"

record() {
  local lang=$1
  KAMAE_LANG=$lang asciinema rec -q --overwrite --cols 132 --rows 28 -c ./demo.sh "demo-$lang.cast"
  svg-term --in "demo-$lang.cast" --out "demo-$lang.svg" --window --width 132 --height 28 --padding 12
  rm "demo-$lang.cast"
}

TITLE="stops secrets from leaking through Claude Code" \
S1="Scan any text for secrets" K1="my key is AKIAIOSFODNN7EXAMPLE" \
S2="Claude Code sends each prompt to kamae before submitting it" \
S3="The agent tries to write a secret via the shell, split across quotes" \
S4="Ordinary commands pass through untouched" OK="'allowed'" \
record en

TITLE="Claude Code üzerinden secret sızmasını engeller" \
S1="Herhangi bir metni secret için tara" K1="anahtarım AKIAIOSFODNN7EXAMPLE" \
S2="Claude Code her prompt'u göndermeden önce kamae'ye iletir" \
S3="Ajan bir secret'ı shell ile, tırnaklarla bölerek yazmaya çalışıyor" \
S4="Sıradan komutlar etkilenmeden geçer" OK="'izin verildi'" \
record tr

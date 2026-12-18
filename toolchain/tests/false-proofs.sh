#!/bin/sh
# Shows that the built antt refuses each false proof under false-proofs/ with the words in its file `reason`, and
# accepts the harmless twin beside it. It needs RATTLE_DIR and TOOLCHAIN_OUT, as run-antt does.
# shellcheck source-path=SCRIPTDIR
set -eu
set -o pipefail

tests=$(cd "$(dirname "$0")" && pwd -P)
# shellcheck source=check.sh
. "$tests/check.sh"
run_antt=$tests/../run-antt
RATTLE_CHECKED=$("$tests/../check-rattle")
export RATTLE_CHECKED

# checked PROJECT: runs antt check on PROJECT, prints its output indented, and exits with antt's status.
checked() {
  status=0
  output=$("$run_antt" "$1" antt check --no-cache src 2>&1) || status=$?
  printf '%s\n' "$output" | sed 's/^/     /'
  return "$status"
}

# refused_for_its_reason CASE: antt exits with status 1, a refusal, and its output holds the words in CASE/reason.
refused_for_its_reason() {
  reason=$(cat "$1/reason")
  status=0
  output=$(checked "$1/refused") || status=$?
  printf '%s\n' "$output"
  [ "$status" -eq 1 ] || return 1
  case $output in *"$reason"*) return 0 ;; *) return 1 ;; esac
}

twin_passes() {
  checked "$1/twin"
}

for case in "$tests"/false-proofs/*/; do
  name=$(basename "$case")
  check "$name: the false proof is refused for its own reason" refused_for_its_reason "${case%/}"
  check "$name: its harmless twin passes" twin_passes "${case%/}"
done
finish

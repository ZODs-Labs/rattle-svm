# shellcheck shell=sh
# Sourced by the tests in this folder: check prints ok or FAIL for one check, refuses is the check that a command
# fails saying what it should, and finish exits with status 1 if any check failed.
failures=0

# check SENTENCE COMMAND...: prints whether COMMAND succeeded, under SENTENCE.
check() {
  sentence=$1
  shift
  if "$@"; then
    printf 'ok   %s\n' "$sentence"
  else
    printf 'FAIL %s\n' "$sentence"
    failures=$((failures + 1))
  fi
}

# refuses TEXT COMMAND...: succeeds if COMMAND fails and what it printed holds TEXT; prints that, indented.
refuses() {
  refused_text=$1
  shift
  if refused_output=$("$@" 2>&1); then
    printf '     it succeeded, printing: %s\n' "$refused_output"
    return 1
  fi
  printf '%s\n' "$refused_output" | sed 's/^/     /'
  case $refused_output in
    *"$refused_text"*) return 0 ;;
    *) return 1 ;;
  esac
}

finish() {
  if [ "$failures" -ne 0 ]; then
    printf '%d of the checks above failed\n' "$failures"
    exit 1
  fi
}

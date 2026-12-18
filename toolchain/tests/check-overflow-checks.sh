#!/bin/sh
# Shows that check-overflow-checks passes a log only when every rustc command in it turns overflow checks on.
# shellcheck source-path=SCRIPTDIR
set -eu
set -o pipefail

tests=$(cd "$(dirname "$0")" && pwd -P)
# shellcheck source=check.sh
. "$tests/check.sh"
check_overflow=$tests/../check-overflow-checks
work=$(mktemp -d "${TMPDIR:-/tmp}/check-overflow-checks.XXXXXX")
trap 'rm -rf "$work"' EXIT

# rustc NAME FLAGS: one line of `cargo build -v`, compiling the crate NAME with FLAGS. Its backticks are cargo's.
# shellcheck disable=SC2016
rustc() {
  printf '     Running `/usr/local/rustup/toolchains/x/bin/rustc --crate-name %s --edition=2024 src/lib.rs %s -C metadata=1`\n' \
    "$1" "$2"
}

# log_of LINE...: writes the lines to a fresh log and prints its path.
log_of() {
  printf '%s\n' "$@" >"$work/build.log"
  printf '%s\n' "$work/build.log"
}

# passes LINE...: succeeds if the log of LINE... passes.
passes() {
  "$check_overflow" "$(log_of "$@")" >/dev/null 2>&1
}

# refused TEXT LINE...: the log of LINE... is refused with a message that holds TEXT.
refused() {
  refused_because=$1
  shift
  refuses "$refused_because" "$check_overflow" "$(log_of "$@")"
}

on=$(rustc libc '-C opt-level=3 -C overflow-checks=on')
by_assertions=$(rustc antt_appendvec '-C opt-level=3 -C debug-assertions=on')
# shellcheck disable=SC2016
build_script='     Running `/out/target/release/build/libc/1/build-script-build`'
off='was compiled without overflow checks'
# shellcheck disable=SC2016
dangling='     Running `/x/bin/rustc --crate-name libc src/lib.rs -C overflow-checks=on -C`'

check "a log where every crate has -C overflow-checks=on passes" passes "$on" "$on"
check "debug assertions with no overflow-checks option pass" passes "$on" "$by_assertions"
check "a line that runs a build script is not a compilation" passes "$on" "$build_script"
check "a later overflow-checks=on wins over an earlier off" \
  passes "$(rustc libc '-C overflow-checks=off -C overflow-checks=on')"

for spelling in '-C overflow-checks' '-C overflow-checks=y' '-C overflow-checks=yes' '-C overflow-checks=true' \
  '-Coverflow-checks=on' '-C overflow_checks=on' '--codegen overflow-checks=on' '--codegen=overflow-checks=on'; do
  check "$spelling turns the checks on" passes "$(rustc libc "-C opt-level=3 $spelling")"
done

for spelling in '-C overflow-checks=off' '-C overflow-checks=no' '-C overflow-checks=n' '-C overflow-checks=false' \
  '-Coverflow-checks=off' '-C overflow_checks=off' '-Coverflow_checks=no' '--codegen overflow-checks=off' \
  '--codegen=overflow-checks=off' "'-Coverflow-checks=off'"; do
  check "a later $spelling is refused" refused "libc $off" "$(rustc libc "-C overflow-checks=on $spelling")"
done

check "overflow-checks=off wins over debug-assertions=on after it" \
  refused "$off" "$(rustc antt '-C overflow-checks=off -C debug-assertions=on')"
check "overflow-checks=off wins over debug-assertions=on before it" \
  refused "$off" "$(rustc antt '-C debug-assertions=on -C overflow-checks=off')"
check "debug assertions turned off again are refused" \
  refused "$off" "$(rustc antt '-C debug-assertions=on -C debug-assertions=off')"
check "-C debug-assertions=no alone is refused" refused "$off" "$(rustc antt '-C debug-assertions=no')"
check "a crate that names neither option is refused, by name" \
  refused "num_bigint was compiled with neither overflow-checks nor debug-assertions named" \
  "$on" "$(rustc num_bigint '-C opt-level=3')"
check "a value that is no switch is refused" \
  refused "is no switch" "$(rustc libc '-C overflow-checks=maybe')"
check "an argument file, which the log cannot show, is refused" \
  refused "the argument file @/tmp/flags" "$(rustc libc '-C overflow-checks=on @/tmp/flags')"
check "a -C with no option after it is refused" refused "a -C with no option after it" "$dangling"
check "a quoted text that looks like a flag is not one" \
  refused "$off" "$(rustc libc "-C overflow-checks=off --cfg 'x -Coverflow-checks=on'")"
check "a log with no rustc command is refused" refused "holds no rustc command" "    Finished release"
check "an empty log is refused" refused "holds no rustc command" ""

missing_log_is_a_usage_error() {
  status=0
  "$check_overflow" "$work/absent.log" 2>/dev/null || status=$?
  [ "$status" -eq 2 ]
}
check "a log that cannot be read is a usage error, status 2" missing_log_is_a_usage_error
finish

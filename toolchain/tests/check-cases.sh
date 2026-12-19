#!/bin/sh
# Shows that check-cases passes only when the project, its tests and each case behave, and fails on each way they
# can't. It runs a copy of this folder whose run-antt and check-rattle are stubs, under TMPDIR, so it needs neither.
# shellcheck source-path=SCRIPTDIR
set -eu
set -o pipefail

tests=$(cd "$(dirname "$0")" && pwd -P)
# shellcheck source=check.sh
. "$tests/check.sh"
work=$(mktemp -d "${TMPDIR:-/tmp}/check-cases.XXXXXX")
trap 'rm -rf "$work"' EXIT

# The stub run-antt answers `run-antt FOLDER antt check --no-cache PATH` with the words in FOLDER/PATH/output and the
# status in FOLDER/PATH/status, so a test says how antt would answer each project.
cp -R "$(cd "$tests/.." && pwd -P)" "$work/toolchain"
printf '#!/bin/sh\ncat "$1/$5/output"\nexit "$(cat "$1/$5/status")"\n' >"$work/toolchain/run-antt"
printf '#!/bin/sh\necho /nowhere\n' >"$work/toolchain/check-rattle"
chmod +x "$work/toolchain/run-antt" "$work/toolchain/check-rattle"
check_cases=$work/toolchain/check-cases

# answers FOLDER PATH STATUS WORDS: antt answers the project at FOLDER/PATH with STATUS, printing WORDS.
answers() {
  mkdir -p "$work/$1/$2"
  printf '%s\n' "$3" >"$work/$1/$2/status"
  printf '%s\n' "$4" >"$work/$1/$2/output"
}

# behaving FOLDER: a project, its tests and one case `broken/wrong` that all behave.
behaving() {
  answers "$1" src 0 "src/Lib.antt: 1 declaration(s) admitted, 0 rejected"
  answers "$1" tests/src 0 "tests/src/Lib.antt: 2 declaration(s) admitted, 0 rejected"
  answers "$1" broken/wrong/refused/src 1 "TypeMismatch: in \`claim\`: the two types are \`Path ℕ 16 8\`"
  answers "$1" broken/wrong/twin/src 0 "src/Lib.antt: 2 declaration(s) admitted, 0 rejected"
  printf '%s\n' "TypeMismatch: in \`claim\`" >"$work/$1/broken/wrong/reason"
}

# prints_its_count FOLDER COUNT: check-cases says that FOLDER holds COUNT cases.
prints_its_count() {
  output=$("$check_cases" "$work/$1" 2>&1) || true
  printf '%s\n' "$output" | grep '^cases below ' | sed 's/^/     /'
  printf '%s\n' "$output" | grep -q "^cases below .*/$1: $2\$"
}

# passes_every_check FOLDER: check-cases succeeds on FOLDER, with four checks and no failure.
passes_every_check() {
  status=0
  output=$("$check_cases" "$work/$1" 2>&1) || status=$?
  printf '%s\n' "$output" | grep -E '^(ok|FAIL)' | sed 's/^/     /'
  [ "$status" -eq 0 ] && [ "$(printf '%s\n' "$output" | grep -c '^ok ')" -eq 4 ] &&
    ! printf '%s\n' "$output" | grep -q '^FAIL'
}

behaving good
behaving other-words && answers other-words broken/wrong/refused/src 1 "TypeMismatch: in \`other\`"
behaving accepted && answers accepted broken/wrong/refused/src 0 "src/Lib.antt: 1 declaration(s) admitted"
behaving at-a-limit && answers at-a-limit broken/wrong/refused/src 3 "TypeMismatch: in \`claim\`, at a limit"
behaving twin-refused && answers twin-refused broken/wrong/twin/src 1 "TypeMismatch: in \`claim\`"
behaving no-twin && rm -r "$work/no-twin/broken/wrong/twin"
behaving project-refused && answers project-refused src 1 "TypeMismatch: in \`solana\`"
behaving tests-refused && answers tests-refused tests/src 1 "TypeMismatch: in \`has_no_threads\`"
behaving no-reason && rm "$work/no-reason/broken/wrong/reason"
behaving stray-twin && answers stray-twin other/twin/src 0 "src/Lib.antt: 1 declaration(s) admitted"
behaving empty-reason && printf '\n' >"$work/empty-reason/broken/wrong/reason"
mkdir "$work/empty"

# Verifies RQ-VER-059.
check "a project, its tests and a case that all behave pass" passes_every_check good
# Verifies RQ-VER-059.
check "a refused project that prints other words than its reason fails" \
  refuses "FAIL broken/wrong: the refused project is refused" "$check_cases" "$work/other-words"
# Verifies RQ-VER-059.
check "a refused project that antt accepts fails" \
  refuses "FAIL broken/wrong: the refused project is refused" "$check_cases" "$work/accepted"
# Verifies RQ-VER-059.
check "a refused project that meets a limit, status 3, fails, as a limit is no refusal" \
  refuses "FAIL broken/wrong: the refused project is refused" "$check_cases" "$work/at-a-limit"
# Verifies RQ-VER-059.
check "a harmless twin that antt refuses fails" \
  refuses "FAIL broken/wrong: its harmless twin is accepted" "$check_cases" "$work/twin-refused"
# Verifies RQ-VER-059.
check "a case with no twin fails" refuses "FAIL broken/wrong: its harmless twin is accepted" "$check_cases" "$work/no-twin"
# Verifies RQ-VER-059.
check "a project that antt refuses fails" refuses "FAIL the project is accepted" "$check_cases" "$work/project-refused"
# Verifies RQ-VER-059.
check "tests that antt refuses fail" refuses "FAIL its tests are accepted" "$check_cases" "$work/tests-refused"
# Verifies RQ-VER-059.
check "a refused/ and twin/ with no reason beside them are refused" \
  refuses "no file reason stands beside" "$check_cases" "$work/no-reason"
# Verifies RQ-VER-059.
check "a twin/ with no reason beside it is refused" refuses "beside other/twin," "$check_cases" "$work/stray-twin"
# Verifies RQ-VER-059.
check "an empty reason is refused" refuses "broken/wrong/reason is empty" "$check_cases" "$work/empty-reason"
# Verifies RQ-VER-059.
check "it prints how many cases it found" prints_its_count good 1
# Verifies RQ-VER-059.
check "a folder with nothing to check is refused" refuses "nothing to check" "$check_cases" "$work/empty"
# Verifies RQ-VER-059.
check "a folder that does not exist is refused" refuses "is not a folder" "$check_cases" "$work/absent"
# Verifies RQ-VER-059.
check "no FOLDER is a usage error" refuses "usage: check-cases FOLDER" "$check_cases"
finish

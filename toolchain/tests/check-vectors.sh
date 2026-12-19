#!/bin/sh
# Shows that check-vectors runs each step in order, with the arguments that it must give, and fails each way it can,
# from a copy of this folder in a repository of its own under TMPDIR whose programs are all stubs.
# shellcheck source-path=SCRIPTDIR
set -eu
set -o pipefail

tests=$(cd "$(dirname "$0")" && pwd -P)
# shellcheck source=check.sh
. "$tests/check.sh"
work=$(mktemp -d "${TMPDIR:-/tmp}/check-vectors.XXXXXX")
trap 'rm -rf "$work"' EXIT
repository=$work/repository
stubs=$work/stubs
mkdir -p "$repository/verify/vectors/tests/golden" "$repository/theory/conformance" "$repository/spec/solana" \
  "$stubs" "$work/tmp" "$work/home"
cp -R "$(cd "$tests/.." && pwd -P)" "$repository/toolchain"
printf 'vectors: 2\nread: 2\nrefused: 0\n' >"$repository/verify/vectors/tests/golden/stable-vm-serialization.txt"
: >"$repository/verify/vectors/known-refusals"
: >"$repository/verify/Cargo.toml"
printf '*.ignored\n' >"$repository/.gitignore"
printf 'harness\n' >"$repository/theory/conformance/README.md"
printf 'model\n' >"$repository/spec/solana/README.md"
printf '[status]\n\tshowUntrackedFiles = no\n' >"$work/home/.gitconfig"

# The stubs. Each answers as the folder that SCENARIO names says, and records how it was called in its calls file.
# shellcheck disable=SC2016
printf '#!/bin/sh\ncat "$SCENARIO/fetched"\nexit "$(cat "$SCENARIO/fetch.status")"\n' \
  >"$repository/verify/vectors/fetch"
printf '#!/bin/sh\necho /nowhere\n' >"$repository/toolchain/check-rattle"
# shellcheck disable=SC2016
printf '#!/bin/sh\nwhile [ "$1" != --bin ]; do shift; done\nbin=$2\nshift 3\nexec "%s/$bin" "$@"\n' "$stubs" \
  >"$stubs/cargo"
# shellcheck disable=SC2016
printf '#!/bin/sh\nif [ "$1" = --declarations ]; then cat "$SCENARIO/declarations"; else cat "$SCENARIO/counts"; fi\n' \
  >"$stubs/read-vectors"
# shellcheck disable=SC2016
printf '#!/bin/sh\ncp -R "$SCENARIO/cases" "$2"\nprintf "vectors: 2\\ncases: 2\\nrefused: 0\\n"\n' >"$stubs/write-cases"
cat >"$stubs/timeout" <<'STUB'
#!/bin/sh
# A timeout that records its options and deadline, then runs the command in its place.
options=
while [ "${1#-}" != "$1" ]; do
  options="$options $1"
  shift
done
printf 'timeout%s %s\n' "$options" "$1" >>"$SCENARIO/calls"
shift
exec "$@"
STUB
cat >"$stubs/judge-cases" <<'STUB'
#!/bin/sh
# The verdict as the scenario gives it: the plan for `report`, the summary for `recheck`, or a failure.
mode=$1
shift
printf 'judge-cases %s %s\n' "$mode" "$*" >>"$SCENARIO/calls"
if [ -s "$SCENARIO/$mode.fails" ]; then
  cat "$SCENARIO/$mode.fails" >&2
  exit 1
fi
if [ "$mode" = report ]; then
  cat "$SCENARIO/plan"
else
  cat "$SCENARIO/summary"
fi
STUB
cat >"$repository/toolchain/run-antt" <<'STUB'
#!/bin/sh
# AnTT's report, writing a file into the cache for each module of the scenario; and the slow kernel, which refuses a
# cache that holds a module in part, and records whether each file it is given is the report's own, linked, or a copy.
mounted=no
if [ "$1" = --mount-repository ]; then
  mounted=yes
  shift
fi
program=$2
shift 2
printf '%s %s %s\n' "$mounted" "$program" "$*" >>"$SCENARIO/calls"
[ -z "${RATTLE_COPY:-}" ] || printf 'RATTLE_COPY %s\n' "$RATTLE_COPY" >>"$SCENARIO/calls"
if [ "$program" = antt ]; then
  printf 'cache files before: %s\n' "$(ls -A "$ANTT_CACHE_DIR" | wc -l | tr -d ' ')" >>"$SCENARIO/calls"
  printf '%s\n' "$ANTT_CACHE_DIR" >"$SCENARIO/report-cache"
  while IFS= read -r module; do
    : >"$ANTT_CACHE_DIR/$module.oantt"
  done <"$SCENARIO/modules"
  echo '{}'
  exit "$(cat "$SCENARIO/report.status")"
fi
for file in "$ANTT_CACHE_DIR"/*.oantt; do
  if [ -e "$file" ] && grep -q -x -F -e "$(basename "$file" .oantt)" "$SCENARIO/in-part"; then
    echo "$file holds its module in part"
    exit 1
  fi
done
modules=0
for file in "$ANTT_CACHE_DIR"/*.oantt; do
  [ -e "$file" ] || continue
  modules=$((modules + 1))
  if [ "$file" -ef "$(cat "$SCENARIO/report-cache")/$(basename "$file")" ]; then
    echo "linked $(basename "$file")" >>"$SCENARIO/calls"
  else
    echo "copied $(basename "$file")" >>"$SCENARIO/calls"
  fi
done
echo 'kernel: proved'
printf '"/cache": %s modules checked; not checked: 0 files with statements alone, ' "$modules"
printf '0 second files with the same items; not read: 0 other files\nchecked: 3 items\npassed\n'
STUB
chmod +x "$repository/verify/vectors/fetch" "$repository/toolchain/check-rattle" "$repository/toolchain/run-antt" \
  "$stubs"/*
git -C "$repository" init -q
git -C "$repository" add .
git -C "$repository" -c user.name=test -c user.email=test@example.invalid commit -q -m 'a repository to check'
check_vectors=$repository/toolchain/check-vectors

# scenario NAME: a scenario in which every step agrees: two vectors, three claims, one call of the slow kernel.
scenario() {
  mkdir -p "$work/$1/cases/src"
  printf 'verified test-vectors\n' >"$work/$1/fetched"
  echo 0 >"$work/$1/fetch.status"
  cp "$repository/verify/vectors/tests/golden/stable-vm-serialization.txt" "$work/$1/counts"
  printf 'Case_a_1 3 allowed hashed\nCase_b_2 2 allowed\n' >"$work/$1/declarations"
  printf 'pub mod Case_a_1\npub mod Case_b_2\n' >"$work/$1/cases/src/Lib.antt"
  printf 'Cases\nCases.Case_a_1\nCases.Case_b_2\n' >"$work/$1/modules"
  echo 0 >"$work/$1/report.status"
  : >"$work/$1/plan"
  printf 'case modules: 2\nclaims rechecked by the slow kernel, none resting on an axiom: 3\n' >"$work/$1/summary"
  : >"$work/$1/in-part"
}

# run SCENARIO: check-vectors under the scenario, with a home whose git configuration hides untracked files.
run() {
  : >"$work/$1/calls"
  PATH="$stubs:$PATH" SCENARIO=$work/$1 RATTLE_SVM_VECTORS=$work/vectors TMPDIR=$work/tmp HOME=$work/home \
    "$check_vectors"
}

# passes SCENARIO: check-vectors succeeds, prints the commit first and the verdict's summary, and leaves nothing.
passes() {
  status=0
  output=$(run "$@" 2>&1) || status=$?
  printf '%s\n' "$output" | sed 's/^/     /'
  commit=$(git -C "$repository" rev-parse HEAD)
  [ "$status" -eq 0 ] && [ -z "$(ls -A "$work/tmp")" ] &&
    case $output in "commit $commit"*"case modules: 2"*) true ;; *) false ;; esac
}

# called SCENARIO PATTERN COUNT: the scenario's calls hold COUNT lines that match the extended PATTERN.
called() {
  [ "$(grep -c -E -e "$2" "$work/$1/calls" || true)" -eq "$3" ]
}

# runs_each_program_with_its_arguments: AnTT once, mounting the repository, into an empty cache; the judge's report
# on the declarations, the report and the known refusals; one call of the slow kernel over the cache, with exactly the
# cases' native extensions, no axiom and no claim to show; and the judge's recheck of the cache's names and its lines.
runs_each_program_with_its_arguments() {
  passes good || return 1
  sed 's/^/     /' "$work/good/calls"
  called good '^yes antt report src$' 1 && called good '^cache files before: 0$' 1 &&
    called good '^judge-cases report [^ ]*/declarations [^ ]*/report\.json [^ ]*/known-refusals$' 1 &&
    called good ' --allow-native-ext ' 1 &&
    called good '^no antt-core --kernel proved --allow-native-ext nat,char,string /cache$' 1 &&
    called good '^judge-cases recheck .*/known-refusals [^ ]*/recheck-files [^ ]*/recheck\.out$' 1
}

# runs_each_call_in_this_process_group: AnTT's report and the slow kernel each run under timeout --foreground, which
# keeps them in check-vectors' process group, so that a deadline's signal on the whole run reaches them.
runs_each_call_in_this_process_group() {
  passes good || return 1
  grep '^timeout' "$work/good/calls" | sed 's/^/     /'
  called good '^timeout --foreground 600$' 2 && called good '^timeout' 2
}

# rechecks_links_to_the_cache: the slow kernel is given a hard link to each module's file of the report's cache, never
# a copy, and the judge is given their names.
rechecks_links_to_the_cache() {
  passes good || return 1
  grep -E '^(linked|copied) ' "$work/good/calls" | sed 's/^/     /'
  called good '^linked ' 3 && called good '^copied ' 0
}

# runs_on_the_checkout_though_a_copy_is_named: with RATTLE_COPY exported, the run passes, and no call of run-antt sees
# it, so every call runs on the checkout.
runs_on_the_checkout_though_a_copy_is_named() {
  (
    RATTLE_COPY=$work/a-copy
    export RATTLE_COPY
    passes with-copy
  ) || return 1
  called with-copy '^RATTLE_COPY ' 0
}

scenario good
scenario with-copy
scenario in-part && echo Cases.Case_a_1 >"$work/in-part/in-part" &&
  printf 'module-in-part Cases.Case_a_1\n' >"$work/in-part/plan"
scenario report-fails && echo 'judge-cases: the run fails: Cases.Case_a_1 is not admitted in full: axioms 1' \
  >"$work/report-fails/report.fails"
scenario recheck-fails && echo 'judge-cases: the slow kernel did not end with passed' \
  >"$work/recheck-fails/recheck.fails"
scenario fetch-fails && echo 1 >"$work/fetch-fails/fetch.status"
scenario fewer-read && printf 'vectors: 2\nread: 1\nrefused: 1\n' >"$work/fewer-read/counts"
scenario at-a-limit && echo 3 >"$work/at-a-limit/report.status"

# Verifies RQ-VER-060.
check "every step that agrees passes, prints the commit and the verdict, and leaves nothing behind" passes good
# Verifies RQ-VER-060, RQ-VER-062.
check "each program runs once, with the arguments it must have" runs_each_program_with_its_arguments
# Verifies RQ-VER-062.
check "the slow kernel rechecks hard links to the cache's files, and copies none" rechecks_links_to_the_cache
# Verifies RQ-VER-067.
check "each call runs under timeout --foreground, so a deadline on the run reaches it" \
  runs_each_call_in_this_process_group
check "a RATTLE_COPY that the caller exports is not followed: the cases run on the checkout" \
  runs_on_the_checkout_though_a_copy_is_named
# Verifies RQ-VER-060.
check "the recheck reads no file of a module that the plan leaves out" passes in-part
# Verifies RQ-VER-060.
check "a report that judge-cases fails fails the run" refuses "AnTT's report fails the run" run report-fails
# Verifies RQ-VER-062.
check "a recheck that judge-cases fails fails the run" \
  refuses "the slow kernel's recheck fails the run" run recheck-fails
# Verifies RQ-VER-024.
check "vectors that the fetch does not verify are refused" refuses "does not verify the vectors" run fetch-fails
# Verifies RQ-VER-060.
check "a reader that reads fewer vectors than were recorded fails" \
  refuses "the reader's counts differ from those recorded" run fewer-read
# Verifies RQ-VER-060.
check "a report that meets a limit, status 3, fails, as a limit is no verdict" \
  refuses "ended with status 3, which is no verdict" run at-a-limit

# changed WHAT REFUSAL COMMAND...: runs COMMAND in the repository to make WHAT, checks that check-vectors refuses to
# run saying REFUSAL, and undoes it.
changed() {
  what=$1
  refusal=$2
  shift 2
  (cd "$repository" && "$@")
  result=0
  refuses "$refusal" run good || result=1
  git -C "$repository" update-index --no-assume-unchanged --no-skip-worktree -- spec/solana/README.md \
    theory/conformance/README.md
  git -C "$repository" config --unset status.showUntrackedFiles || true
  git -C "$repository" checkout -q -- theory spec
  git -C "$repository" clean -q -f -d -x -- theory spec
  printf '     (%s)\n' "$what"
  return "$result"
}
uncommitted="theory/ or spec/ holds a change"
# Verifies RQ-VER-061.
check "an untracked file in spec/ is refused, though the home's git configuration hides untracked files" \
  changed "an untracked file" "$uncommitted" touch spec/solana/New.antt
# Verifies RQ-VER-061.
check "an untracked file is refused when the repository's own configuration hides untracked files" \
  changed "an untracked file, hidden by the repository" "$uncommitted" \
  sh -c 'git config status.showUntrackedFiles no && touch theory/conformance/New.antt'
# Verifies RQ-VER-061.
check "an ignored file in theory/ is refused" changed "an ignored file" "$uncommitted" \
  touch theory/conformance/cache.ignored
# Verifies RQ-VER-061.
check "a change to a tracked file in theory/ is refused" changed "a change" "$uncommitted" \
  sh -c 'echo more >>theory/conformance/README.md'
# Verifies RQ-VER-061.
check "a file marked assume-unchanged is refused" changed "assume-unchanged" "assume-unchanged" \
  sh -c 'git update-index --assume-unchanged spec/solana/README.md && echo more >>spec/solana/README.md'
# Verifies RQ-VER-061.
check "a file marked skip-worktree is refused" changed "skip-worktree" "skip-worktree" \
  sh -c 'git update-index --skip-worktree theory/conformance/README.md && echo more >>theory/conformance/README.md'
# Verifies RQ-VER-061.
check "a call with arguments is a usage error" refuses "usage: check-vectors" "$check_vectors" extra
# Verifies RQ-VER-061.
check "RATTLE_SVM_VECTORS unset is refused" \
  refuses "RATTLE_SVM_VECTORS is not set" env -u RATTLE_SVM_VECTORS "$check_vectors"
finish

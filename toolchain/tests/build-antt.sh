#!/bin/sh
# Shows that build-antt refuses outputs it must not write, passes docker the flags that pin and isolate the build,
# gates overflow checks and hashes the programs. toolchain/README.md says what it needs and what it replaces.
# shellcheck source-path=SCRIPTDIR
set -eu
set -o pipefail

tests=$(cd "$(dirname "$0")" && pwd -P)
# shellcheck source=check.sh
. "$tests/check.sh"
source=$("$tests/../check-rattle")
work=$(mktemp -d "${TMPDIR:-/tmp}/build-antt.XXXXXX")
trap 'rm -rf "$work"' EXIT
work=$(cd "$work" && pwd -P)

# The test runs a copy of this toolchain folder, in a repository of its own, whose antt.sha256 pins what the
# recording docker below makes.
repo=$work/repo
mkdir "$repo"
cp -R "$(cd "$tests/.." && pwd -P)" "$repo/toolchain"
build_antt=$repo/toolchain/build-antt
made_antt=$(printf 'antt\n' | sha256sum | cut -c1-64)
made_antt_core=$(printf 'antt-core\n' | sha256sum | cut -c1-64)

# pin TEXT: makes TEXT the copy's antt.sha256.
pin() {
  printf '%s\n' "$1" >"$repo/toolchain/antt.sha256"
}
pinned_as_made="linux/testing  $made_antt  antt
linux/testing  $made_antt_core  antt-core"
pin "$pinned_as_made"

rattle=$work/rattle
git clone --quiet "$source" "$rattle"
git -C "$rattle" checkout --quiet --detach "$(sed -n 's/^commit //p' "$tests/../rattle.rev")"
RATTLE_DIR=$rattle
export RATTLE_DIR
rust=$(sed -n 's/^channel = "\([^"]*\)"$/\1/p' "$rattle/antt/rust-toolchain.toml")

# This docker records each call in FAKE_DOCKER_CALLS and names FAKE_PLATFORM as its own. Its build writes an image
# id, and its run of cargo build prints FAKE_BUILD_LOG, leaves two programs in /out, and exits with FAKE_BUILD_STATUS.
mkdir "$work/bin"
cat >"$work/bin/docker" <<'EOF'
#!/bin/sh
printf '%s\n' "$*" >>"$FAKE_DOCKER_CALLS"
case $1 in
  version) printf '%s\n' "$FAKE_PLATFORM" ;;
  build)
    while [ "$#" -gt 1 ]; do
      [ "$1" = --iidfile ] && printf 'sha256:%064d\n' 1 >"$2"
      shift
    done
    ;;
  run)
    case $* in
      *"cargo build"*)
        out=$(printf '%s\n' "$*" | sed -n 's/.*type=bind,src=\([^,]*\),dst=\/out.*/\1/p')
        mkdir -p "$out/target/release"
        printf 'antt\n' >"$out/target/release/antt"
        printf 'antt-core\n' >"$out/target/release/antt-core"
        cat "$FAKE_BUILD_LOG"
        exit "$FAKE_BUILD_STATUS"
        ;;
    esac
    ;;
esac
EOF
chmod +x "$work/bin/docker"
PATH=$work/bin:$PATH

# log NAME FLAGS: a build log at $work/NAME.log whose one rustc command has FLAGS, with measure's line. The backticks
# are cargo's.
# shellcheck disable=SC2016
log() {
  {
    printf '     Running `/x/bin/rustc --crate-name antt --edition=2024 src/main.rs %s`\n' "$2"
    printf 'measure: exit 0, wall 1.0 s, peak anonymous memory 1 MiB, memory.peak 1 MiB\n'
  } >"$work/$1.log"
}
log checked '-C opt-level=3 -C overflow-checks=on'
log unchecked '-C opt-level=3 -C overflow-checks=on -C overflow-checks=off'
grep -v '^measure: ' "$work/checked.log" >"$work/unmeasured.log"
FAKE_DOCKER_CALLS=$work/calls
FAKE_BUILD_LOG=$work/checked.log
FAKE_BUILD_STATUS=0
FAKE_PLATFORM=linux/testing
export FAKE_DOCKER_CALLS FAKE_BUILD_LOG FAKE_BUILD_STATUS FAKE_PLATFORM

# refused TEXT TOOLCHAIN_OUT: build-antt refuses TOOLCHAIN_OUT with a message that holds TEXT.
refused() {
  refuses "$1" env TOOLCHAIN_OUT="$2" "$build_antt"
}

# refused_build TEXT NAME=VALUE...: a build into a new folder, with those variables, is refused with TEXT.
refused_build() {
  refused_because=$1
  shift
  rm -rf "$work/out"
  refuses "$refused_because" env "$@" TOOLCHAIN_OUT="$work/out" "$build_antt"
}

# refused_with_log TEXT LOG STATUS: a build whose cargo prints LOG and exits with STATUS is refused, leaving no bin/.
refused_with_log() {
  refused_build "$1" FAKE_BUILD_LOG="$2" FAKE_BUILD_STATUS="$3" && [ ! -e "$work/out/bin" ]
}

# refused_with_pins TEXT PINS: a build is refused with TEXT while antt.sha256 holds PINS.
refused_with_pins() {
  pin "$2"
  refused_build "$1" FAKE_PLATFORM=linux/testing
  refused_status=$?
  pin "$pinned_as_made"
  return "$refused_status"
}

builds() {
  : >"$FAKE_DOCKER_CALLS"
  TOOLCHAIN_OUT=$1 "$build_antt" >/dev/null 2>&1
}

# a_call_holds TEXT: some docker call of the last build had TEXT in its arguments.
a_call_holds() {
  grep -F -- "$1" "$FAKE_DOCKER_CALLS" >/dev/null
}

# every_run_holds TEXT: each docker run of the last build had TEXT in its arguments, and there was one.
every_run_holds() {
  runs=$(grep -c '^run ' "$FAKE_DOCKER_CALLS" || true)
  with=$(grep '^run ' "$FAKE_DOCKER_CALLS" | grep -c -F -- "$1" || true)
  [ "$runs" -gt 0 ] && [ "$runs" -eq "$with" ]
}

hashes_match_the_programs() {
  (cd "$work/empty/bin" && sha256sum --check --status ../bin.sha256) &&
    cmp -s "$work/empty/rattle.rev" "$repo/toolchain/rattle.rev"
}

mkdir "$work/used" && touch "$work/used/old.log"
touch "$work/file"
mkdir "$work/hidden" && touch "$work/hidden/.old"
ln -s "$rattle/antt" "$work/link-into-rattle"

check "TOOLCHAIN_OUT unset is refused" refuses "TOOLCHAIN_OUT is not set" env -u TOOLCHAIN_OUT "$build_antt"
check "a folder inside the Rattle checkout is refused" refused "lies inside the repository" "$rattle/antt/out"
check "the Rattle checkout itself is refused" refused "lies inside the repository" "$rattle"
check "a link into the Rattle checkout is refused" refused "lies inside the repository" "$work/link-into-rattle"
check "a folder inside this repository is refused" refused "lies inside the repository" "$repo/toolchain/tests/out"
check "a folder whose parent is missing is refused" refused "does not exist" "$work/absent/out"
check "a file is refused" refused "is not a folder" "$work/file"
check "a folder with files in it is refused" refused "is not empty" "$work/used"
check "a folder with only a hidden file in it is refused" refused "is not empty" "$work/hidden"

check "a new folder outside every repository is built in" builds "$work/new"
mkdir "$work/empty"
check "an empty folder outside every repository is built in" builds "$work/empty"
check "the image is built with --no-cache" a_call_holds "build --no-cache"
check "the image is built for the platform that docker names" a_call_holds "--platform linux/testing --build-arg"
check "every run names that platform" every_run_holds "run --rm --platform linux/testing"
check "the image gets the toolchain that Rattle's rust-toolchain.toml names" a_call_holds "RUST_TOOLCHAIN=$rust"
check "the crates are fetched with --locked" a_call_holds "cargo fetch --locked"
check "cargo builds with no network" a_call_holds "--network none --cpus"
check "cargo builds offline and locked" \
  a_call_holds "measure cargo build --offline --locked --release --verbose -p antt -p antt-core"
check "every run mounts the checkout read only" every_run_holds "type=bind,src=$rattle,dst=/rattle,readonly"
check "every run is held to 6 CPUs and 16 GiB" every_run_holds "--cpus=6 --memory=16g --memory-swap=16g"
check "every run gives gcc SOURCE_DATE_EPOCH=0" every_run_holds "--env SOURCE_DATE_EPOCH=0"
check "bin.sha256 matches the programs, and rattle.rev is copied" hashes_match_the_programs
check "a log with overflow checks off is refused, with no programs left" \
  refused_with_log "antt was compiled without overflow checks" "$work/unchecked.log" 0
check "a log without measure's line is refused" refused_with_log "has no line from measure" "$work/unmeasured.log" 0
check "a cargo build that fails is refused" refused_with_log "the build failed" "$work/checked.log" 101
check "programs other than the pinned ones fail the build" refused_with_pins \
  "the programs built differ from the ones that toolchain/antt.sha256 pins for linux/testing" \
  "linux/testing  $made_antt_core  antt
linux/testing  $made_antt  antt-core"
check "pins that name the programs out of order are refused" refused_with_pins "does not pin linux/testing's antt" \
  "linux/testing  $made_antt_core  antt-core
linux/testing  $made_antt  antt"
check "a platform with no pins fails the build" \
  refused_build "pins no programs for linux/other" FAKE_PLATFORM=linux/other
finish

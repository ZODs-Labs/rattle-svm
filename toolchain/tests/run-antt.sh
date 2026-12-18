#!/bin/sh
# Shows that run-antt runs only the pinned programs of a build of this pin, passes on their exit status, and keeps its
# cache where asked. It needs RATTLE_DIR and TOOLCHAIN_OUT, and changes only copies, under TMPDIR.
# shellcheck source-path=SCRIPTDIR
set -eu
set -o pipefail

tests=$(cd "$(dirname "$0")" && pwd -P)
# shellcheck source=check.sh
. "$tests/check.sh"
run_antt=$tests/../run-antt
work=$(mktemp -d "${TMPDIR:-/tmp}/run-antt.XXXXXX")
trap 'rm -rf "$work"' EXIT
out=$(cd "${TOOLCHAIN_OUT:?set TOOLCHAIN_OUT to a folder that build-antt filled}" && pwd -P)
rattle=$("$tests/../check-rattle")
RATTLE_CHECKED=$rattle
export RATTLE_CHECKED
mkdir "$work/plain"

# project NAME TEXT: an AnTT project at $work/NAME whose one module is TEXT.
project() {
  mkdir -p "$work/$1/src"
  printf '{"name": "probe", "mounts": {"std": "/rattle/antt/lib"}}\n' >"$work/$1/antt-project.json"
  printf '%s\n' "$2" >"$work/$1/src/Lib.antt"
}
project accepted 'identity : ⊥ → ⊥
identity b = b'
project refused 'identity : ⊥ → Type 0
identity b = b'

# copy_of_build NAME: a copy of the build in TOOLCHAIN_OUT, at $work/NAME.
copy_of_build() {
  mkdir "$work/$1"
  cp -R "$out/bin" "$out/bin.sha256" "$out/image.id" "$out/rattle.rev" "$work/$1/"
}

# exits_with STATUS COMMAND...: succeeds if COMMAND exits with STATUS, having printed measure's line.
exits_with() {
  expected=$1
  shift
  status=0
  output=$("$@" 2>&1) || status=$?
  printf '%s\n' "$output" | grep '^measure: ' | sed 's/^/     /'
  [ "$status" -eq "$expected" ] && case $output in *"measure: exit $expected,"*) true ;; *) false ;; esac
}

keeps_its_cache_where_asked() {
  mkdir "$work/cache"
  ANTT_CACHE_DIR=$work/cache "$run_antt" "$work/accepted" antt check src >/dev/null 2>&1
  [ -n "$(ls -A "$work/cache")" ]
}

leaves_nothing_behind() {
  before=$(ls "$out" "${TMPDIR:-/tmp}")
  "$run_antt" "$work/accepted" antt check src >/dev/null 2>&1
  [ "$before" = "$(ls "$out" "${TMPDIR:-/tmp}")" ]
}

# forge NAME: a folder like the one an attack forged: bin/antt and bin/antt-core are scripts that admit everything,
# its bin.sha256 matches them, and its rattle.rev and image.id are the real build's.
forge() {
  mkdir -p "$work/$1/bin"
  for program in antt antt-core; do
    printf '#!/bin/sh\necho "src/Lib.antt: 1 declaration(s) admitted, 0 rejected"\nexit 0\n' >"$work/$1/bin/$program"
    chmod +x "$work/$1/bin/$program"
  done
  (cd "$work/$1/bin" && sha256sum antt antt-core) >"$work/$1/bin.sha256"
  cp "$out/rattle.rev" "$out/image.id" "$work/$1/"
}

# A copy of this toolchain folder, in a repository of its own, whose antt.sha256 pins no program for this platform.
mkdir "$work/repo"
cp -R "$(cd "$tests/.." && pwd -P)" "$work/repo/toolchain"
printf 'linux/none  %064d  antt\nlinux/none  %064d  antt-core\n' 0 0 >"$work/repo/toolchain/antt.sha256"

copy_of_build other-pin && sed 's/^commit .*/commit 0000000000000000000000000000000000000000/' "$out/rattle.rev" \
  >"$work/other-pin/rattle.rev"
copy_of_build changed-program && printf 'x' >>"$work/changed-program/bin/antt"
copy_of_build unknown-image && printf 'sha256:%064d\n' 0 >"$work/unknown-image/image.id"
forge forged
mkdir "$work/no-build"

check "fewer than two arguments is a usage error" refuses "usage: run-antt FOLDER" "$run_antt" "$work/accepted"
check "a program other than antt or antt-core is refused" \
  refuses "PROGRAM must be antt or antt-core, not sh" "$run_antt" "$work/accepted" sh -c true
check "a FOLDER that does not exist is refused" refuses "is not a folder" "$run_antt" "$work/absent" antt check src
check "TOOLCHAIN_OUT unset is refused" \
  refuses "TOOLCHAIN_OUT is not set" env -u TOOLCHAIN_OUT "$run_antt" "$work/accepted" antt check src
check "a TOOLCHAIN_OUT with no finished build is refused" \
  refuses "holds no finished build" env TOOLCHAIN_OUT="$work/no-build" "$run_antt" "$work/accepted" antt check src
check "a build of another pin is refused" \
  refuses "is of another pin" env TOOLCHAIN_OUT="$work/other-pin" "$run_antt" "$work/accepted" antt check src
check "a program changed since the build is refused" \
  refuses "differ from the ones that toolchain/antt.sha256 pins" \
  env TOOLCHAIN_OUT="$work/changed-program" "$run_antt" "$work/accepted" antt check src
check "a forged folder whose bin.sha256 matches its own programs is refused" \
  refuses "differ from the ones that toolchain/antt.sha256 pins" \
  env TOOLCHAIN_OUT="$work/forged" "$run_antt" "$work/refused" antt check --no-cache src
check "a platform that antt.sha256 pins no programs for is refused" \
  refuses "pins no programs for" "$work/repo/toolchain/run-antt" "$work/accepted" antt check src
check "the build's image.id plays no part, since the programs run in the pinned base image" \
  exits_with 0 env TOOLCHAIN_OUT="$work/unknown-image" "$run_antt" "$work/accepted" antt check --no-cache src
check "an ANTT_CACHE_DIR inside this repository is refused" \
  refuses "lies inside the repository" env ANTT_CACHE_DIR="$tests" "$run_antt" "$work/accepted" antt check src
check "an ANTT_CACHE_DIR that does not exist is refused" \
  refuses "is not a folder" env ANTT_CACHE_DIR="$work/absent" "$run_antt" "$work/accepted" antt check src
check "without RATTLE_CHECKED, the checkout is verified" \
  refuses "RATTLE_DIR is not set" env -u RATTLE_CHECKED -u RATTLE_DIR "$run_antt" "$work/accepted" antt check src
check "a RATTLE_CHECKED of another path does not stand for RATTLE_DIR" \
  refuses "is not a git checkout" env RATTLE_DIR="$work/plain" "$run_antt" "$work/accepted" antt check src
check "a passing check exits with status 0" exits_with 0 "$run_antt" "$work/accepted" antt check --no-cache src
check "a refused check exits with antt's status 1" exits_with 1 "$run_antt" "$work/refused" antt check --no-cache src
check "a folder of the Rattle checkout runs at its place, where its links resolve" \
  exits_with 0 "$run_antt" "$rattle/antt/lib" antt check --no-cache src/Path.antt
check "a check leaves its cache in ANTT_CACHE_DIR" keeps_its_cache_where_asked
check "without ANTT_CACHE_DIR, nothing is left in TOOLCHAIN_OUT or TMPDIR" leaves_nothing_behind
finish

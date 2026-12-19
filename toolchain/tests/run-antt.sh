#!/bin/sh
# Shows that run-antt runs only the pinned programs of this pin's build, passes on their status, runs a folder at its
# place, keeps its cache and mounts /repo where asked. It needs RATTLE_DIR and TOOLCHAIN_OUT; it changes only copies.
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
# These checks are of runs on the checkout, so a caller's patched copy takes no part.
unset RATTLE_COPY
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

# A docker that answers `version` as docker does here, for `create` keeps its arguments, one a line, in the file that
# DOCKER_ARGUMENTS names, so that a check can read the container's mounts, and for `start` prints measure's line.
mkdir "$work/recording-docker"
platform=$(docker version --format '{{.Server.Os}}/{{.Server.Arch}}')
# shellcheck disable=SC2016
{
  printf '#!/bin/sh\ncase $1 in\n  version) echo %s ;;\n' "$platform"
  printf '  create) shift; printf "%%s\\n" "$@" >"$DOCKER_ARGUMENTS" ;;\n'
  printf '  start) echo "measure: exit 0, wall 0.0 s" ;;\nesac\n'
} >"$work/recording-docker/docker"
chmod +x "$work/recording-docker/docker"
ours=$(cd "$tests/../.." && pwd -P)

# recorded_arguments NAME OPTION...: runs run-antt with OPTION... and the docker above, keeping the container's
# arguments in $work/NAME.
recorded_arguments() {
  name=$1
  shift
  PATH="$work/recording-docker:$PATH" DOCKER_ARGUMENTS="$work/$name" \
    "$run_antt" "$@" "$work/accepted" antt check src >/dev/null 2>&1
}

# mounts_this_repository_read_only_when_asked: with the option, the container mounts each top-level entry of this
# repository that git tracks read only at its place below /repo, and the repository's root nowhere; its other
# arguments are those of the call without the option, but for the folder of copies, which names the container too.
mounts_this_repository_read_only_when_asked() {
  recorded_arguments plain-call && recorded_arguments repository-call --mount-repository || return 1
  ! grep -q 'dst=/repo' "$work/plain-call" || return 1
  git -C "$ours" ls-tree --name-only HEAD | while IFS= read -r entry; do
    [ ! -e "$ours/$entry" ] || echo "type=bind,src=$ours/$entry,dst=/repo/$entry,readonly"
  done | sort >"$work/repository-wanted"
  grep -A1 -x -e --mount "$work/repository-call" | grep -F 'dst=/repo' | sort >"$work/repository-mounted"
  diff "$work/repository-wanted" "$work/repository-mounted" | sed 's/^/     /'
  cmp -s "$work/repository-wanted" "$work/repository-mounted" && [ -s "$work/repository-mounted" ] || return 1
  awk '$0 == "--mount" { held = 1; next }
    held { held = 0; if ($0 !~ /,dst=\/repo\//) print "--mount" } $0 !~ /,dst=\/repo\// { print }' \
    "$work/repository-call" | sed -E 's|run-antt\.[A-Za-z0-9]+|COPIES|' >"$work/without-repository"
  sed -E 's|run-antt\.[A-Za-z0-9]+|COPIES|' "$work/plain-call" >"$work/plain-call-copies"
  diff "$work/plain-call-copies" "$work/without-repository" | sed 's/^/     /'
  cmp -s "$work/plain-call-copies" "$work/without-repository"
}

# A docker that keeps the arguments of each call but `version` in $work/signalled-calls, and sends SIGNAL to run-antt,
# its caller, in the call that WHEN names: `create`, or `start`, which then runs on until it is stopped.
mkdir "$work/signalling-docker"
# shellcheck disable=SC2016
{
  printf '#!/bin/sh\n[ "$1" = version ] && echo %s && exit 0\necho "$*" >>%s\n' "$platform" "$work/signalled-calls"
  printf '[ "$1" = "$WHEN" ] || exit 0\nkill -s "$SIGNAL" "$PPID"\n[ "$1" = start ] && exec sleep 30\nexit 0\n'
} >"$work/signalling-docker/docker"
chmod +x "$work/signalling-docker/docker"

# stops_its_container_on SIGNAL WHEN STATUS: run-antt, sent SIGNAL in docker's call WHEN, removes the container by the
# name it was created under, running or not, removes its copies and exits with STATUS. A shell cannot trap a signal
# ignored when it started, as SIGINT is in a background job such as heavy runs, so perl gives it SIGINT's default.
stops_its_container_on() {
  : >"$work/signalled-calls"
  rm -rf "$work/signalled-tmp" && mkdir "$work/signalled-tmp"
  status=0
  # shellcheck disable=SC2016
  PATH="$work/signalling-docker:$PATH" SIGNAL=$1 WHEN=$2 TMPDIR=$work/signalled-tmp timeout 60 \
    perl -e '$SIG{INT} = "DEFAULT"; exec @ARGV or die "exec: $!\n"' "$run_antt" "$work/accepted" antt check src \
    >/dev/null 2>&1 || status=$?
  sed 's/^/     /' "$work/signalled-calls" | cut -c1-100
  name=$(sed -n 's/^create --rm --name \([^ ]*\) .*/\1/p' "$work/signalled-calls")
  left=$(find "$work/signalled-tmp" -mindepth 1 | tr '\n' ' ')
  printf '     status %s, left in TMPDIR: %s\n' "$status" "$left"
  [ "$status" -eq "$3" ] && [ -n "$name" ] && grep -q -x -F "rm --force $name" "$work/signalled-calls" &&
    [ -z "$left" ]
}

# never_starts_a_container_created_before_a_signal: a signal while the container is created removes it, and nothing
# starts it.
never_starts_a_container_created_before_a_signal() {
  stops_its_container_on TERM create 143 && ! grep -q '^start ' "$work/signalled-calls"
}

# runs_at_its_place_in_this_repository: a folder of this repository runs at its place below /work, where its top-level
# entry is mounted read only, and the repository's own root is not.
runs_at_its_place_in_this_repository() {
  PATH="$work/recording-docker:$PATH" DOCKER_ARGUMENTS="$work/inside-call" \
    "$run_antt" "$ours/spec/solana" antt check src >/dev/null 2>&1 || return 1
  grep -A1 -x -e --workdir "$work/inside-call" | sed 's/^/     /'
  [ "$(grep -A1 -x -e --workdir "$work/inside-call" | tail -1)" = /work/spec/solana ] &&
    grep -q -x -F "type=bind,src=$ours/spec,dst=/work/spec,readonly" "$work/inside-call" &&
    ! grep -q -F "dst=/work," "$work/inside-call"
}

# A repository of its own under TMPDIR, whose git tracks a copy of this folder and a project, beside an untracked file
# at its top.
tracked=$work/tracked
mkdir -p "$tracked/spec/project/src"
cp -R "$(cd "$tests/.." && pwd -P)" "$tracked/toolchain"
cp "$work/accepted/antt-project.json" "$tracked/spec/project/"
cp "$work/accepted/src/Lib.antt" "$tracked/spec/project/src/"
git -C "$tracked" init -q
git -C "$tracked" add toolchain spec
git -C "$tracked" -c user.name=test -c user.email=test@example.invalid commit -q -m 'a repository to run in'
printf 'private\n' >"$tracked/notes.local.md"
mkdir "$tracked/untracked"
tracked=$(cd "$tracked" && pwd -P)

# mounts_only_what_git_tracks_at_repo: with --mount-repository, below /repo too, that repository's container sees each
# tracked top-level entry, and neither the untracked file, nor .git, nor the repository's root.
mounts_only_what_git_tracks_at_repo() {
  PATH="$work/recording-docker:$PATH" DOCKER_ARGUMENTS="$work/tracked-repository-call" \
    "$tracked/toolchain/run-antt" --mount-repository "$work/accepted" antt check src >/dev/null 2>&1 || return 1
  grep -F 'dst=/repo' "$work/tracked-repository-call" | sed 's/^/     /'
  grep -q -x -F "type=bind,src=$tracked/spec,dst=/repo/spec,readonly" "$work/tracked-repository-call" &&
    grep -q -x -F "type=bind,src=$tracked/toolchain,dst=/repo/toolchain,readonly" "$work/tracked-repository-call" &&
    ! grep -q -e 'notes\.local\.md' -e '\.git' -e 'dst=/repo,' "$work/tracked-repository-call"
}

# mounts_only_what_git_tracks: of that repository, the container mounts each tracked top-level entry at its place,
# and neither the untracked file, nor .git, nor the repository's root.
mounts_only_what_git_tracks() {
  PATH="$work/recording-docker:$PATH" DOCKER_ARGUMENTS="$work/tracked-call" \
    "$tracked/toolchain/run-antt" "$tracked/spec/project" antt check src >/dev/null 2>&1 || return 1
  grep -F "$tracked" "$work/tracked-call" | sed 's/^/     /'
  grep -q -x -F "type=bind,src=$tracked/spec,dst=/work/spec,readonly" "$work/tracked-call" &&
    grep -q -x -F "type=bind,src=$tracked/toolchain,dst=/work/toolchain,readonly" "$work/tracked-call" &&
    ! grep -q -e 'notes\.local\.md' -e '\.git' -e 'dst=/work,' "$work/tracked-call"
}

# finds_no_repository_without_the_option: a project of this repository, named by its path under /repo, is not there.
finds_no_repository_without_the_option() {
  status=0
  "$run_antt" "$work/accepted" antt check --no-cache /repo/toolchain/tests/false-proofs/hole/twin/src \
    >/dev/null 2>&1 || status=$?
  [ "$status" -ne 0 ]
}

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
# Verifies RQ-VER-066.
check "a folder of this repository runs at its place below /work, where its top-level entry is mounted" \
  runs_at_its_place_in_this_repository
# Verifies RQ-VER-066.
check "so a project of this repository may mount a folder above its own by a relative path" \
  exits_with 0 "$run_antt" "$ours/spec/solana/tests/broken/has-threads/twin" antt check --no-cache src
# Verifies RQ-VER-066.
check "the container sees no untracked top-level file and no .git, only what git tracks" mounts_only_what_git_tracks
# Verifies RQ-VER-066.
check "a folder below a top-level entry that git does not track is refused" \
  refuses "which this repository's git does not track" "$tracked/toolchain/run-antt" "$tracked/untracked" antt check src
# Verifies RQ-VER-067.
check "on SIGTERM, as a deadline sends, it removes its container by name, removes its copies and exits 143" \
  stops_its_container_on TERM start 143
# Verifies RQ-VER-067.
check "on SIGINT it does the same and exits 130" stops_its_container_on INT start 130
# Verifies RQ-VER-067.
check "a signal while the container is created removes it before anything starts it" \
  never_starts_a_container_created_before_a_signal
check "a check leaves its cache in ANTT_CACHE_DIR" keeps_its_cache_where_asked
check "without ANTT_CACHE_DIR, nothing is left in TOOLCHAIN_OUT or TMPDIR" leaves_nothing_behind
# Verifies RQ-VER-061.
check "with --mount-repository, a project of this repository is checked under /repo" exits_with 0 \
  "$run_antt" --mount-repository "$work/accepted" antt check --no-cache /repo/toolchain/tests/false-proofs/hole/twin/src
# Verifies RQ-VER-061.
check "without it, nothing of this repository is under /repo" finds_no_repository_without_the_option
# Verifies RQ-VER-061, RQ-VER-066.
check "it mounts only what this repository's git tracks, read only, below /repo, and changes no other argument" \
  mounts_this_repository_read_only_when_asked
# Verifies RQ-VER-066.
check "below /repo the container sees no untracked top-level file and no .git" mounts_only_what_git_tracks_at_repo
finish

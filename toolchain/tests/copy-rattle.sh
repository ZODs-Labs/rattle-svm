#!/bin/sh
# Shows that copy-rattle makes the patched copy only from the pinned tree and patches that apply exactly, and that
# run-antt mounts one only while its manifest holds. Its check-rattle and docker are stubs, on a stand-in Rattle.
# shellcheck source-path=SCRIPTDIR
set -eu
set -o pipefail

tests=$(cd "$(dirname "$0")" && pwd -P)
# shellcheck source=check.sh
. "$tests/check.sh"
tree_hash=$tests/../tree-hash
work=$(mktemp -d "${TMPDIR:-/tmp}/copy-rattle.XXXXXX")
trap 'rm -rf "$work"' EXIT
work=$(cd "$work" && pwd -P)
# The stand-ins are made with git, which no configuration of the caller's may sign, prefix or colour.
GIT_CONFIG_GLOBAL=/dev/null
GIT_CONFIG_NOSYSTEM=1
export GIT_CONFIG_GLOBAL GIT_CONFIG_NOSYSTEM

# commit_all REPOSITORY: commits every file in REPOSITORY.
commit_all() {
  git -C "$1" add -A
  git -C "$1" -c user.name=test -c user.email=test@example.invalid commit --quiet -m stand-in
}

# A stand-in Rattle: the generated logic's project file, which the patch changes, a generate.sh, a library of the
# logic, AnTT's library, and the link to it that Rattle's own projects mount.
rattle=$work/rattle
mkdir -p "$rattle/rattle/logic/generated" "$rattle/rattle/logic/guarantees" "$rattle/rattle/bootstrap/mounts" \
  "$rattle/rattle/antt" "$rattle/antt/lib"
printf '{\n  "name": "RattleGenerated",\n  "mounts": {\n    "RattleLinuxSignatures": "../linux/signatures"\n  }\n}\n' \
  >"$rattle/rattle/logic/generated/antt-project.json"
printf '{"name": "RattleGuarantees", "mounts": {}}\n' >"$rattle/rattle/logic/guarantees/antt-project.json"
printf '#!/bin/bash\n' >"$rattle/rattle/bootstrap/mounts/generate.sh"
chmod +x "$rattle/rattle/bootstrap/mounts/generate.sh"
printf '%s\n' '-- stand-in' >"$rattle/antt/lib/Lib.antt"
ln -s ../../antt/lib "$rattle/rattle/antt/lib"
git init --quiet -b main "$rattle"
commit_all "$rattle"
commit=$(git -C "$rattle" rev-parse HEAD)

# patch_giving NAME PROJECT: at $work/NAME.patch, a patch that makes the generated logic mount Solana's place and gives
# that place the project file PROJECT, made in an edited clone at $work/edit-NAME.
patch_giving() {
  git clone --quiet "$rattle" "$work/edit-$1"
  sed 's|"RattleLinuxSignatures": "../linux/signatures"|"RattleSolanaSignatures": "../solana/signatures"|' \
    "$rattle/rattle/logic/generated/antt-project.json" >"$work/edit-$1/rattle/logic/generated/antt-project.json"
  mkdir -p "$work/edit-$1/rattle/logic/solana/signatures"
  printf '%s\n' "$2" >"$work/edit-$1/rattle/logic/solana/signatures/antt-project.json"
  git -C "$work/edit-$1" add -A
  git -C "$work/edit-$1" diff --cached --no-color --no-ext-diff >"$work/$1.patch"
}

# The patches: the first gives Solana's place a project file that mounts the logic and AnTT's library through its link
# and enables one allowed extension; the second, made on top of it, also fills the place's src/.
patch_giving place '{"name": "RattleSolanaSignatures", "mounts": {"RattleGuarantees": "../../guarantees",
  "std": "../../../antt/lib"}, "native-extensions": ["nat"]}'
commit_all "$work/edit-place"
mkdir "$work/edit-place/rattle/logic/solana/signatures/src"
printf '%s\n' '-- from a patch' >"$work/edit-place/rattle/logic/solana/signatures/src/Lib.antt"
git -C "$work/edit-place" add -A
git -C "$work/edit-place" diff --cached --no-color --no-ext-diff >"$work/source.patch"

# This repository as the commands see it: this folder with stubs, the stand-in's pin, one patch, and a library.
repo=$work/repo
mkdir -p "$repo/spec/solana/signatures/src"
cp -R "$(cd "$tests/.." && pwd -P)" "$repo/toolchain"
cat >"$repo/toolchain/check-rattle" <<'EOF'
#!/bin/sh
[ -n "${RATTLE_DIR:-}" ] || { echo "check-rattle: RATTLE_DIR is not set." >&2; exit 1; }
echo "$RATTLE_DIR"
EOF
printf 'commit %s\ntree-sha256 %s\n' "$commit" "$("$tree_hash" "$rattle")" >"$repo/toolchain/rattle.rev"
rm -rf "$repo/toolchain/patches" && mkdir "$repo/toolchain/patches"
cp "$work/place.patch" "$repo/toolchain/patches/0001-stand-in.patch"
printf '%s\n' '-- the library' >"$repo/spec/solana/signatures/src/Lib.antt"
mkdir "$repo/tools"
printf 'spec/solana/signatures/src/Lib.antt nat\n' >"$repo/tools/allowed-native-extensions.txt"
printf '# No copy is pinned until the first is made.\n' >"$repo/toolchain/copy.sha256"

# A build whose programs the stand-in's antt.sha256 pins for the platform that the docker below names.
mkdir -p "$work/out/bin" "$work/project"
printf 'antt\n' >"$work/out/bin/antt" && printf 'antt-core\n' >"$work/out/bin/antt-core"
cp "$repo/toolchain/rattle.rev" "$work/out/rattle.rev"
(cd "$work/out/bin" && sha256sum antt antt-core) | sed 's/^/linux\/testing  /' >"$repo/toolchain/antt.sha256"

# This docker names linux/testing as its platform. Its run and its create, as run-antt calls them, keep their arguments,
# one a line, in DOCKER_ARGUMENTS; its run, given a tree mounted writable at /rattle as copy-rattle gives one, plays
# generate.sh there and exits with GENERATE_STATUS.
mkdir "$work/bin"
cat >"$work/bin/docker" <<'EOF'
#!/bin/sh
case $1 in
  version) echo linux/testing ;;
  run)
    shift
    printf '%s\n' "$@" >"${DOCKER_ARGUMENTS:-/dev/null}"
    for argument in "$@"; do
      case $argument in
        type=bind,src=*,dst=/rattle)
          tree=${argument#type=bind,src=}
          mkdir -p "${tree%,dst=/rattle}/rattle/build/mounts"
          printf 'generated\n' >"${tree%,dst=/rattle}/rattle/build/mounts/generated"
          exit "${GENERATE_STATUS:-0}"
          ;;
      esac
    done
    echo 'measure: exit 0, wall 0.0 s' >&2
    ;;
  create)
    shift
    printf '%s\n' "$@" >"${DOCKER_ARGUMENTS:-/dev/null}"
    ;;
  start) echo 'measure: exit 0, wall 0.0 s' >&2 ;;
esac
EOF
chmod +x "$work/bin/docker"
PATH=$work/bin:$PATH
RATTLE_DIR=$rattle
TOOLCHAIN_OUT=$work/out
export PATH RATTLE_DIR TOOLCHAIN_OUT
unset RATTLE_COPY RATTLE_CHECKED
mkdir "$work/copies"

# variant NAME: a copy of the repository above at $work/NAME, to change one input in.
variant() {
  cp -R "$repo" "$work/$1"
}

# copy_of NAME CHANGE...: a copy of the good copy at $work/copies/NAME, in which CHANGE runs.
copy_of() {
  name=$1
  shift
  cp -R "$work/copies/good" "$work/copies/$name"
  (cd "$work/copies/$name" && "$@")
}

# refuses_and_leaves_nothing TEXT COPY COMMAND...: COMMAND is refused saying TEXT, and leaves no folder at COPY.
refuses_and_leaves_nothing() {
  text=$1
  left=$2
  shift 2
  refuses "$text" "$@" && [ ! -e "$left" ]
}

# makes_the_copy_and_its_manifest: the good copy holds the patched tree, the library and what generate.sh wrote, and
# its manifest names the commit, the patch, the library's source and the tree, as they are.
makes_the_copy_and_its_manifest() {
  good=$work/copies/good
  DOCKER_ARGUMENTS=$work/generate-arguments "$repo/toolchain/copy-rattle" "$good" >"$work/good-output" || return 1
  grep -q RattleSolanaSignatures "$good/tree/rattle/logic/generated/antt-project.json" &&
    cmp -s "$repo/spec/solana/signatures/src/Lib.antt" "$good/tree/rattle/logic/solana/signatures/src/Lib.antt" &&
    [ -f "$good/tree/rattle/build/mounts/generated" ] || return 1
  printf 'commit %s\npatch %s 0001-stand-in.patch\nsignatures %s\nafter-generate %s\n' "$commit" \
    "$(sha256sum <"$work/place.patch" | cut -c1-64)" "$("$tree_hash" "$repo/spec/solana/signatures/src")" \
    "$("$tree_hash" "$good/tree")" >"$work/expected-manifest"
  diff "$work/expected-manifest" "$good/manifest" | sed 's/^/     /'
  cmp -s "$work/expected-manifest" "$good/manifest"
}

# generates_in_the_copy_with_no_network: generate.sh ran in the base image with no network, on the copy's tree alone.
generates_in_the_copy_with_no_network() {
  arguments=$work/generate-arguments
  [ "$(grep -A1 -x -e --network "$arguments" | tail -1)" = none ] &&
    grep -q -x -F "type=bind,src=$work/copies/good/tree,dst=/rattle" "$arguments" &&
    grep -q -x -F "$(sed -n 's/^FROM //p' "$repo/toolchain/Dockerfile")" "$arguments" &&
    [ "$(grep -A1 -x -e --workdir "$arguments" | tail -1)" = /rattle/rattle ] &&
    [ "$(tail -2 "$arguments" | head -1)" = bash ] && [ "$(tail -1 "$arguments")" = bootstrap/mounts/generate.sh ]
}

# prints_the_line_to_pin: copy-rattle printed the line that pins the good copy, and that no pin holds it yet.
prints_the_line_to_pin() {
  sed 's/^/     /' "$work/good-output" | tail -1
  grep -q -x -F "toolchain/copy.sha256 does not pin this copy, so run-antt refuses it until it holds this line: \
linux/testing  $("$tree_hash" "$work/copies/good/tree")" "$work/good-output"
}

# says_when_the_pin_holds_it: a second copy of the same inputs is the tree that the pin holds, and copy-rattle says so.
says_when_the_pin_holds_it() {
  "$repo/toolchain/copy-rattle" "$work/copies/good-again" >"$work/good-again-output" || return 1
  grep -q -x -F "toolchain/copy.sha256 pins this copy: linux/testing  $("$tree_hash" "$work/copies/good/tree")" \
    "$work/good-again-output"
}

# project_refused NAME TEXT PROJECT: a patch that gives Solana's place the project file PROJECT makes no copy: it is
# refused saying TEXT, and leaves nothing.
project_refused() {
  variant "$1"
  patch_giving "$1" "$3"
  cp "$work/$1.patch" "$work/$1/toolchain/patches/0001-stand-in.patch"
  refuses_and_leaves_nothing "$2" "$work/copies/$1" "$work/$1/toolchain/copy-rattle" "$work/copies/$1"
}

# runs_on CHANGE...: run-antt checks the project on the good copy, and CHANGE holds of the container's arguments.
runs_on() {
  DOCKER_ARGUMENTS=$work/run-arguments RATTLE_COPY=$work/copies/good env -u RATTLE_DIR \
    "$repo/toolchain/run-antt" "$work/project" antt check src 2>/dev/null || return 1
  "$@" "$work/run-arguments"
}

mounts_the_copy_read_only() {
  grep -q -x -F "type=bind,src=$work/copies/good/tree,dst=/rattle,readonly" "$1"
}

# mounts_the_copy_and_this_repository: with --mount-repository too, the container has both, each read only.
mounts_the_copy_and_this_repository() {
  DOCKER_ARGUMENTS=$work/both-arguments RATTLE_COPY=$work/copies/good "$repo/toolchain/run-antt" --mount-repository \
    "$work/project" antt check src 2>/dev/null || return 1
  mounts_the_copy_read_only "$work/both-arguments" &&
    grep -q -x -F "type=bind,src=$repo,dst=/repo,readonly" "$work/both-arguments"
}

# runs_at_its_place_in_the_copy: a folder of the copy's tree runs at its own place under /rattle.
runs_at_its_place_in_the_copy() {
  DOCKER_ARGUMENTS=$work/place-arguments RATTLE_COPY=$work/copies/good "$repo/toolchain/run-antt" \
    "$work/copies/good/tree/rattle/logic/solana/signatures" antt check src 2>/dev/null || return 1
  [ "$(grep -A1 -x -e --workdir "$work/place-arguments" | tail -1)" = /rattle/rattle/logic/solana/signatures ]
}

copy_rattle=$repo/toolchain/copy-rattle
# Verifies RQ-VER-064.
check "a copy is made of the pinned tree, its patch, its library and generate.sh, with a manifest of each" \
  makes_the_copy_and_its_manifest
# Verifies RQ-VER-064.
check "generate.sh runs in the base image with no network, on the copy's tree" generates_in_the_copy_with_no_network
# Verifies RQ-VER-064.
check "copy-rattle prints the line that would pin the copy, and that the pin does not hold it" prints_the_line_to_pin
printf 'linux/testing  %s\n' "$("$tree_hash" "$work/copies/good/tree")" >>"$repo/toolchain/copy.sha256"
# Verifies RQ-VER-064.
check "a second copy of the same inputs is the pinned tree, and copy-rattle says so" says_when_the_pin_holds_it
# Verifies RQ-VER-064.
check "no COPY is a usage error" refuses "usage: copy-rattle COPY" "$copy_rattle"
# Verifies RQ-VER-064.
check "a checkout that check-rattle refuses is refused" refuses_and_leaves_nothing "RATTLE_DIR is not set" \
  "$work/copies/unchecked" env -u RATTLE_DIR "$copy_rattle" "$work/copies/unchecked"
# Verifies RQ-VER-064.
check "a COPY that exists is refused" refuses "exists. Name a new folder" "$copy_rattle" "$work/copies/good"
# Verifies RQ-VER-064.
check "a COPY inside this repository is refused" refuses "lies inside the repository" "$copy_rattle" "$repo/copy"

variant other-tree
sed 's/^tree-sha256 .*/tree-sha256 0000000000000000000000000000000000000000000000000000000000000000/' \
  "$repo/toolchain/rattle.rev" >"$work/other-tree/toolchain/rattle.rev"
# Verifies RQ-VER-064.
check "an archive of the commit whose files differ from the pinned tree hash is refused, and no copy is left" \
  refuses_and_leaves_nothing "but toolchain/rattle.rev pins 0000000000" "$work/copies/other-tree" \
  "$work/other-tree/toolchain/copy-rattle" "$work/copies/other-tree"

variant broken-patch
sed 's/"name": "RattleGenerated"/"name": "RattleElsewhere"/' "$work/place.patch" \
  >"$work/broken-patch/toolchain/patches/0001-stand-in.patch"
# Verifies RQ-VER-064.
check "a patch whose context differs from the tree does not apply exactly, and no copy is left" \
  refuses_and_leaves_nothing "0001-stand-in.patch does not apply exactly" "$work/copies/broken-patch" \
  "$work/broken-patch/toolchain/copy-rattle" "$work/copies/broken-patch"

variant no-place
rm "$work/no-place/toolchain/patches/0001-stand-in.patch"
# Verifies RQ-VER-064.
check "patches that make no place for a library of spec/solana are refused, and no copy is left" \
  refuses_and_leaves_nothing "no patch makes a place for spec/solana/signatures" "$work/copies/no-place" \
  "$work/no-place/toolchain/copy-rattle" "$work/copies/no-place"

variant source-patch
cp "$work/source.patch" "$work/source-patch/toolchain/patches/0002-stand-in.patch"
# Verifies RQ-VER-064.
check "a patch that fills a library's src/ is refused, and no copy is left" \
  refuses_and_leaves_nothing "a patch writes rattle/logic/solana/signatures/src" "$work/copies/source-patch" \
  "$work/source-patch/toolchain/copy-rattle" "$work/copies/source-patch"

# Verifies RQ-VER-064.
check "a place whose project file declares axioms is refused" \
  project_refused axioms 'holds "axioms"' '{"name": "S", "mounts": {}, "axioms": ["probe.chosen"]}'
# Verifies RQ-VER-064.
check "a place whose project file reads its source from elsewhere is refused" \
  project_refused other-source 'holds "src"' '{"name": "S", "src": "../../linux/signatures/src", "mounts": {}}'
# Verifies RQ-VER-064.
check "a place that enables an extension that tools/allowed-native-extensions.txt does not allow is refused" \
  project_refused native "enables string, which tools/allowed-native-extensions.txt does not allow" \
  '{"name": "S", "mounts": {}, "native-extensions": ["nat", "string"]}'
# Verifies RQ-VER-064.
check "a place whose native extensions are not a list of names is refused" project_refused natives-not-a-list \
  "native extensions that are not a list of names" '{"name": "S", "mounts": {}, "native-extensions": "nat"}'
# Verifies RQ-VER-064.
check "a place that mounts a folder of Rattle outside its logic is refused" project_refused outside-the-logic \
  "mounts ../../../bootstrap, which lies outside" '{"name": "S", "mounts": {"B": "../../../bootstrap"}}'
# Verifies RQ-VER-064.
check "a place that mounts the whole of Rattle's logic is refused" \
  project_refused the-whole-logic "mounts ../.., which lies outside" '{"name": "S", "mounts": {"L": "../.."}}'
# Verifies RQ-VER-064.
check "a place that mounts a folder that is not there is refused" \
  project_refused absent-mount "mounts ../absent, which is no folder" '{"name": "S", "mounts": {"A": "../absent"}}'
# Verifies RQ-VER-064.
check "a place whose mounts are not an object of paths is refused" project_refused mounts-not-an-object \
  "mounts that are not an object of paths" '{"name": "S", "mounts": ["../../guarantees"]}'
# Verifies RQ-VER-064.
check "a place whose project file is no JSON object is refused" \
  project_refused not-an-object "is no JSON object" '["name", "mounts"]'

variant no-source
rm -r "$work/no-source/spec/solana/signatures/src"
# Verifies RQ-VER-064.
check "a library with no source in spec/solana is refused, and no copy is left" \
  refuses_and_leaves_nothing "spec/solana/signatures/src is not a folder" "$work/copies/no-source" \
  "$work/no-source/toolchain/copy-rattle" "$work/copies/no-source"

# Verifies RQ-VER-064.
check "a generate.sh that fails fails the copy, and no copy is left" \
  refuses_and_leaves_nothing "generate.sh failed in the copy with status 2" "$work/copies/not-generated" \
  env GENERATE_STATUS=2 "$copy_rattle" "$work/copies/not-generated"

# Verifies RQ-VER-065.
check "a copy whose manifest holds is mounted read only at /rattle, with no checkout" runs_on mounts_the_copy_read_only
# Verifies RQ-VER-065.
check "a folder of the copy runs at its place under /rattle" runs_at_its_place_in_the_copy
# Verifies RQ-VER-065.
check "with --mount-repository, the copy is mounted at /rattle and this repository at /repo" \
  mounts_the_copy_and_this_repository

# refused_copy TEXT REPOSITORY COPY: run-antt of REPOSITORY refuses COPY saying TEXT.
refused_copy() {
  refuses "$1" env RATTLE_COPY="$3" "$2/toolchain/run-antt" "$work/project" antt check src
}

variant other-commit
sed 's/^commit .*/commit 0000000000000000000000000000000000000000/' "$repo/toolchain/rattle.rev" \
  >"$work/other-commit/toolchain/rattle.rev"
# Verifies RQ-VER-065.
check "a copy of another commit than the one pinned now is refused at its manifest's line 1" \
  refused_copy "line 1 of its manifest reads \"commit $commit\"" "$work/other-commit" "$work/copies/good"

variant changed-patch
printf 'A header changed since.\n' | cat - "$work/place.patch" >"$work/changed-patch/toolchain/patches/0001-stand-in.patch"
# Verifies RQ-VER-065.
check "a copy made before its patch changed is refused at its manifest's line 2" \
  refused_copy "line 2 of its manifest reads \"patch" "$work/changed-patch" "$work/copies/good"

variant added-patch
cp "$work/source.patch" "$work/added-patch/toolchain/patches/0002-stand-in.patch"
# Verifies RQ-VER-065.
check "a copy made before a patch was added is refused where the new patch's line stands" \
  refused_copy "line 3 of its manifest reads \"signatures" "$work/added-patch" "$work/copies/good"

variant changed-source
printf '%s\n' '-- changed since' >>"$work/changed-source/spec/solana/signatures/src/Lib.antt"
# Verifies RQ-VER-065.
check "a copy made before its library's source changed is refused at its manifest's line 3" \
  refused_copy "where the inputs and the tree as they are now give \"signatures $("$tree_hash" \
    "$work/changed-source/spec/solana/signatures/src")\"" "$work/changed-source" "$work/copies/good"

copy_of changed-tree touch tree/rattle/logic/added.antt
# Verifies RQ-VER-065.
check "a copy whose tree changed after it was made is refused at its manifest's line 4" \
  refused_copy "line 4 of its manifest reads \"after-generate" "$repo" "$work/copies/changed-tree"

copy_of forged sh -c \
  'touch tree/rattle/logic/forged.antt && sed "4s/.*/after-generate $("$0" tree)/" manifest >m && mv m manifest' \
  "$tree_hash"
# Verifies RQ-VER-065.
check "a forged copy, whose manifest matches its own tree, is refused for the pin" refused_copy \
  "pins $("$tree_hash" "$work/copies/good/tree"): its manifest names the inputs as they are" "$repo" \
  "$work/copies/forged"

variant no-pin
printf '# No copy is pinned.\n' >"$work/no-pin/toolchain/copy.sha256"
# Verifies RQ-VER-065.
check "a platform that toolchain/copy.sha256 pins no copy for is refused" \
  refused_copy "pins no copy for linux/testing" "$work/no-pin" "$work/copies/good"

variant two-pins
printf 'linux/testing  %064d\n' 0 >>"$work/two-pins/toolchain/copy.sha256"
# Verifies RQ-VER-065.
check "a toolchain/copy.sha256 that pins a platform twice is refused" \
  refused_copy "by one SHA-256 of 64 hex digits" "$work/two-pins" "$work/copies/good"

copy_of edited-manifest sh -c 'sed "2s/^patch [0-9a-f]*/patch 0000/" manifest >edited && mv edited manifest'
# Verifies RQ-VER-065.
check "a manifest edited to name other inputs is refused" \
  refused_copy "line 2 of its manifest reads \"patch 0000 0001-stand-in.patch\"" "$repo" "$work/copies/edited-manifest"

copy_of short-manifest sh -c 'sed "\$d" manifest >short && mv short manifest'
# Verifies RQ-VER-065.
check "a manifest with a line missing is refused" \
  refused_copy "line 4 of its manifest is missing" "$repo" "$work/copies/short-manifest"

copy_of long-manifest sh -c 'echo "patch 1 0002-extra.patch" >>manifest'
# Verifies RQ-VER-065.
check "a manifest with a line added is refused" refused_copy \
  "line 5 of its manifest reads \"patch 1 0002-extra.patch\", where the inputs and the tree as they are now give no" \
  "$repo" "$work/copies/long-manifest"

copy_of no-manifest rm manifest
# Verifies RQ-VER-065.
check "a RATTLE_COPY with no manifest is refused" \
  refused_copy "holds no manifest and tree" "$repo" "$work/copies/no-manifest"
# Verifies RQ-VER-065.
check "a RATTLE_COPY that is no folder is refused" refused_copy "is not a folder" "$repo" "$work/copies/absent"
finish

# shellcheck shell=sh
# Sourced by copy-rattle and run-antt, which set $toolchain: a copy's inputs, manifest, pin and checks (ADR-0012).
# shellcheck disable=SC2154

# The libraries of spec/solana that the patched logic reads. Each NAME is copied from spec/solana/NAME/src to
# rattle/logic/solana/NAME/src, in a place whose project file a patch gives.
copied_libraries='signatures'

# patches_in_order: the path of each patch, one a line, in the order of their names in the C locale.
patches_in_order() (
  LC_ALL=C
  export LC_ALL
  for patch in "$toolchain"/patches/*.patch; do
    if [ -f "$patch" ]; then printf '%s\n' "$patch"; fi
  done
)

# library_source NAME: the absolute path of spec/solana/NAME/src, or a refusal if it is no folder.
library_source() {
  [ -d "$toolchain/../spec/solana/$1/src" ] ||
    refuse "spec/solana/$1/src is not a folder, so the library $1 has no source to copy."
  (cd "$toolchain/../spec/solana/$1/src" && pwd -P)
}

# check_library_project NAME TREE: refuses the project file that a patch gives the library NAME in TREE unless it holds
# only a name, mounts and native extensions, each mount is a folder of Rattle's logic or AnTT's library in TREE, and
# tools/allowed-native-extensions.txt allows each extension for spec/solana/NAME/src/Lib.antt.
check_library_project() {
  project=$2/rattle/logic/solana/$1/antt-project.json
  given="rattle/logic/solana/$1/antt-project.json, which a patch gives,"
  keys=$(jq -r 'if type == "object" then keys_unsorted[] else error("not an object") end' "$project" 2>&1) ||
    refuse "$given is no JSON object: $keys"
  for key in $keys; do
    case $key in
      name | mounts | native-extensions) ;;
      *) refuse "$given holds \"$key\", but a library of spec/solana may hold only a name, mounts and native extensions." ;;
    esac
  done
  natives=$(jq -r '."native-extensions" // [] | if type == "array" then .[] else error("not a list") end
    | if type == "string" then . else error("not a name") end' "$project" 2>&1) ||
    refuse "$given has native extensions that are not a list of names: $natives"
  for native in $natives; do
    grep -q -x -F "spec/solana/$1/src/Lib.antt $native" "$toolchain/../tools/allowed-native-extensions.txt" ||
      refuse "$given enables $native, which tools/allowed-native-extensions.txt does not allow for spec/solana/$1."
  done
  mounts=$(jq -r '.mounts | if type == "object" then to_entries[] | .value else error("not an object") end
    | if type == "string" then . else error("not a path") end' "$project" 2>&1) ||
    refuse "$given has mounts that are not an object of paths: $mounts"
  for mount in $mounts; do
    # AnTT takes a library as the file system resolves its folder, so the mount is resolved as it would be.
    folder=$(cd -P "$2/rattle/logic/solana/$1" && cd -P "$mount" 2>/dev/null && pwd -P) ||
      refuse "$given mounts $mount, which is no folder."
    case $folder/ in
      "$2/rattle/logic/"?*/ | "$2/antt/lib/"*) ;;
      *) refuse "$given mounts $mount, which lies outside Rattle's logic and AnTT's library." ;;
    esac
  done
}

# manifest_of TREE: the manifest of a copy whose tree is TREE, from the inputs as they are now: the pinned commit, a line
# `patch SHA-256 NAME` for each patch in order, a line `NAME TREE-HASH` for each copied library's source, and the tree
# hash of TREE.
manifest_of() (
  printf 'commit %s\n' "$(sed -n 's/^commit //p' "$toolchain/rattle.rev")"
  patches_in_order | while IFS= read -r patch; do
    printf 'patch %s %s\n' "$(sha256sum <"$patch" | cut -c1-64)" "${patch##*/}"
  done
  for name in $copied_libraries; do
    library=$(library_source "$name") || exit 1
    printf '%s %s\n' "$name" "$("$toolchain/tree-hash" "$library")"
  done
  printf 'after-generate %s\n' "$("$toolchain/tree-hash" "$1")"
)

# pinned_copy PLATFORM: the tree hash that toolchain/copy.sha256 pins for a copy made on PLATFORM, or a refusal if it
# pins none, or not one hash of 64 hex digits.
pinned_copy() {
  pinned=$(awk -v platform="$1" '$1 == platform { print $2 }' "$toolchain/copy.sha256")
  [ -n "$pinned" ] ||
    refuse "toolchain/copy.sha256 pins no copy for $1. Make one with toolchain/copy-rattle, and pin the line it prints."
  case $pinned in
    *[!0-9a-f]*) refuse "toolchain/copy.sha256 does not pin $1's copy by one SHA-256 of 64 hex digits." ;;
  esac
  [ "${#pinned}" -eq 64 ] || refuse "toolchain/copy.sha256 does not pin $1's copy by one SHA-256 of 64 hex digits."
  printf '%s\n' "$pinned"
}

# verified_copy COPY: the absolute path of the tree of the copy COPY, or a refusal unless its tree hashes to what
# toolchain/copy.sha256 pins, and every line of its manifest is the line that the inputs and the tree give now.
verified_copy() {
  [ -d "$1" ] || refuse "RATTLE_COPY=$1 is not a folder."
  copy=$(cd "$1" && pwd -P)
  [ -f "$copy/manifest" ] && [ -d "$copy/tree" ] ||
    refuse "RATTLE_COPY=$1 holds no manifest and tree. Make the copy with toolchain/copy-rattle."
  pinned=$(pinned_copy "$(docker_platform)") || exit 1
  now=$(manifest_of "$copy/tree") || exit 1
  difference=$(printf '%s\n' "$now" | awk '
    NR == FNR { now[FNR] = $0; lines_now = FNR; next }
    { was[FNR] = $0; lines_was = FNR }
    END {
      lines = lines_now > lines_was ? lines_now : lines_was
      for (line = 1; line <= lines; line++) {
        if (now[line] == was[line] && line <= lines_now && line <= lines_was) continue
        written = line <= lines_was ? "reads \"" was[line] "\"" : "is missing"
        given = line <= lines_now ? "give \"" now[line] "\"" : "give no such line"
        printf "line %d of its manifest %s, where the inputs and the tree as they are now %s", line, written, given
        exit
      }
    }' - "$copy/manifest")
  tree_hash=$(printf '%s\n' "$now" | sed -n 's/^after-generate //p')
  if [ "$tree_hash" != "$pinned" ]; then
    [ -n "$difference" ] ||
      difference="its manifest names the inputs as they are, so the pin is older than they are, or the copy is forged"
    refuse "RATTLE_COPY=$1 has a tree that hashes to $tree_hash, but toolchain/copy.sha256 pins $pinned: $difference."
  fi
  [ -z "$difference" ] ||
    refuse "RATTLE_COPY=$1 was made from other inputs, or has changed since: $difference." \
      "Make a new copy with toolchain/copy-rattle, and pin the line it prints."
  printf '%s\n' "$copy/tree"
}

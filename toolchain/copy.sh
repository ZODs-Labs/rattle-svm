# shellcheck shell=sh
# Sourced by copy-rattle, which sets $toolchain: what the patched copy is made from, and its manifest (ADR-0012).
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

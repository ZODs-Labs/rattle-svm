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

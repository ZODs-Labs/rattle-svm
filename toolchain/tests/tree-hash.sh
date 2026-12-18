#!/bin/sh
# Shows that tree-hash changes with each change that a build can see, and with nothing else.
# shellcheck source-path=SCRIPTDIR
set -eu
set -o pipefail

tests=$(cd "$(dirname "$0")" && pwd -P)
# shellcheck source=check.sh
. "$tests/check.sh"
tree_hash=$tests/../tree-hash
work=$(mktemp -d "${TMPDIR:-/tmp}/tree-hash.XXXXXX")
trap 'rm -rf "$work"' EXIT

fresh_tree() {
  rm -rf "$work/t"
  mkdir -p "$work/t/src" "$work/t/.git"
  printf 'one\n' >"$work/t/src/a.txt"
  chmod 644 "$work/t/src/a.txt"
  printf '#!/bin/sh\n' >"$work/t/run"
  chmod 755 "$work/t/run"
  ln -s src/a.txt "$work/t/link"
  printf 'ref\n' >"$work/t/.git/HEAD"
}

# changes_hash SHELL-TEXT: runs SHELL-TEXT in a fresh tree, and succeeds if the tree's hash moved.
changes_hash() {
  fresh_tree
  before=$("$tree_hash" "$work/t")
  (cd "$work/t" && sh -c "$1")
  [ "$before" != "$("$tree_hash" "$work/t")" ]
}

keeps_hash() {
  ! changes_hash "$1"
}

# refuses_after SHELL-TEXT TEXT: runs SHELL-TEXT in a fresh tree, and succeeds if tree-hash then refuses it with TEXT.
refuses_after() {
  fresh_tree
  (cd "$work/t" && sh -c "$1")
  refuses "$2" "$tree_hash" "$work/t"
}

same_in_two_folders() {
  fresh_tree
  first=$("$tree_hash" "$work/t")
  rm -rf "$work/moved"
  mv "$work/t" "$work/moved"
  [ "$first" = "$("$tree_hash" "$work/moved")" ]
}

check "the same files in another folder have the same hash" same_in_two_folders
check "a changed byte changes the hash" changes_hash "printf 'onf\n' >src/a.txt"
check "an emptied file changes the hash" changes_hash ": >src/a.txt"
check "a new empty file changes the hash" changes_hash "touch src/new.txt"
check "a removed file changes the hash" changes_hash "rm src/a.txt"
check "a renamed file changes the hash" changes_hash "mv src/a.txt src/b.txt"
check "a file made executable changes the hash" changes_hash "chmod 744 src/a.txt"
check "a file no longer executable changes the hash" changes_hash "chmod 644 run"
check "a link to another target changes the hash" changes_hash "rm link && ln -s run link"
check "a link replaced by the file it names changes the hash" changes_hash "rm link && cp src/a.txt link"
check "a change under .git leaves the hash alone" keeps_hash "printf 'other\n' >.git/HEAD"
check "an empty folder leaves the hash alone" keeps_hash "mkdir empty"
check "a new modification time leaves the hash alone" keeps_hash "touch -t 200001010000 src/a.txt"
check "group and other permission bits leave the hash alone" keeps_hash "chmod 666 src/a.txt"
check "a name with a newline is refused" refuses_after "touch 'two
lines'" "a path holds a newline or a backslash"
check "a name with a backslash is refused" refuses_after "touch 'back\\slash'" "a path holds a newline or a backslash"
check "a named pipe is refused" refuses_after "mkfifo pipe" "neither a file, a link nor a directory"
check "a missing folder is refused" refuses_after "rm -rf '$work/t'" "is not a directory"
finish

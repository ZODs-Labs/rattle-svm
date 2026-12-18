#!/bin/sh
# Shows that check-rattle accepts a clean checkout at the pinned commit, and refuses each way a checkout can differ.
# It needs RATTLE_DIR, changes only a clone of it under TMPDIR, and prints each refusal under its check.
# shellcheck source-path=SCRIPTDIR
set -eu
set -o pipefail

tests=$(cd "$(dirname "$0")" && pwd -P)
# shellcheck source=check.sh
. "$tests/check.sh"
check_rattle=$tests/../check-rattle
commit=$(sed -n 's/^commit //p' "$tests/../rattle.rev")

source=$("$check_rattle") || {
  printf 'RATTLE_DIR must name a checkout that check-rattle accepts\n' >&2
  exit 2
}
work=$(mktemp -d "${TMPDIR:-/tmp}/check-rattle.XXXXXX")
trap 'rm -rf "$work"' EXIT
clone=$work/rattle
git clone --quiet "$source" "$clone"
git -C "$clone" checkout --quiet --detach "$commit"
file=antt/README.md

# refused TEXT RATTLE_DIR: check-rattle refuses RATTLE_DIR with a message that holds TEXT.
refused() {
  refuses "$1" env RATTLE_DIR="$2" "$check_rattle"
}

accepts() {
  [ "$(RATTLE_DIR=$1 "$check_rattle")" = "$(cd "$1" && pwd -P)" ]
}

ignores_git_dir() {
  GIT_DIR=/nonexistent RATTLE_DIR=$clone "$check_rattle" >/dev/null
}

check "a clean clone at the pinned commit is accepted" accepts "$clone"
check "a caller's GIT_DIR does not change the verdict" ignores_git_dir
check "RATTLE_DIR unset is refused" refuses "RATTLE_DIR is not set" env -u RATTLE_DIR "$check_rattle"
check "RATTLE_DIR naming no folder is refused" refused "is not a directory" "$work/absent"
mkdir "$work/plain"
check "a folder that is not a git checkout is refused" refused "is not a git checkout" "$work/plain"
check "a folder inside the checkout is refused" refused "lies inside the git checkout" "$clone/antt"

git -C "$clone" -c user.name=check -c user.email=check@example.invalid commit --quiet --allow-empty -m other
check "a checkout at another commit is refused" refused "but toolchain/rattle.rev pins $commit" "$clone"
git -C "$clone" checkout --quiet --detach "$commit"

printf 'changed\n' >>"$clone/$file"
check "a change to a tracked file is refused" refused "changes to tracked files" "$clone"
git -C "$clone" checkout --quiet -- "$file"

git -C "$clone" rm --quiet --cached "$file"
check "a file removed from the index alone is refused" refused "changes to tracked files" "$clone"
git -C "$clone" reset --quiet -- "$file"

chmod +x "$clone/$file"
check "a tracked file made executable is refused" refused "changes to tracked files" "$clone"
chmod -x "$clone/$file"

touch "$clone/antt/new.antt"
check "an untracked file is refused" refused "files that git does not track" "$clone"
rm "$clone/antt/new.antt"

mkdir "$clone/antt/target" && touch "$clone/antt/target/left-over"
check "an ignored file is refused" refused "ignored ones included" "$clone"
rm -r "$clone/antt/target"

git -C "$clone" update-index --skip-worktree "$file" && printf 'hidden\n' >>"$clone/$file"
check "a change hidden by skip-worktree is refused by the tree hash" refused "though git shows no change" "$clone"
git -C "$clone" update-index --no-skip-worktree "$file" && git -C "$clone" checkout --quiet -- "$file"

git -C "$clone" update-index --assume-unchanged "$file" && printf 'hidden\n' >>"$clone/$file"
check "a change hidden by assume-unchanged is refused by the tree hash" refused "though git shows no change" "$clone"
git -C "$clone" update-index --no-assume-unchanged "$file" && git -C "$clone" checkout --quiet -- "$file"

check "the restored clone is accepted again" accepts "$clone"
finish

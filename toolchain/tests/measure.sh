#!/bin/sh
# Shows that measure keeps its command's exit status and reports its time and memory, in the image's base.
# shellcheck source-path=SCRIPTDIR
set -eu
set -o pipefail

tests=$(cd "$(dirname "$0")" && pwd -P)
# shellcheck source=check.sh
. "$tests/check.sh"
base=$(sed -n 's/^FROM //p' "$tests/../Dockerfile")

# measured COMMAND...: runs COMMAND under measure in a fresh container, and prints measure's line alone.
measured() {
  docker run --rm --network none --cpus=1 --memory=1g \
    --mount "type=bind,src=$tests/../measure,dst=/usr/local/bin/measure,readonly" \
    "$base" measure "$@" 2>&1 >/dev/null | grep '^measure: '
}

# shows LINE PATTERN LOW HIGH: succeeds if the number that sed PATTERN takes from LINE is in [LOW, HIGH).
shows() {
  number=$(printf '%s\n' "$1" | sed -n "s/$2/\\1/p")
  if [ -n "$number" ] && awk -v n="$number" -v low="$3" -v high="$4" 'BEGIN { exit !(n >= low && n < high) }'; then
    return 0
  fi
  printf '     measure printed: %s\n' "$1"
  return 1
}

keeps_exit_status() {
  shows "$(measured sh -c 'exit 3')" '^measure: exit \([0-9]*\),.*' 3 4
}

# prints_every_figure: the line names the exit status, the wall time in tenths of a second and both memory figures.
prints_every_figure() {
  line=$(measured true)
  figures='^measure: exit 0, wall [0-9]+[.][0-9] s, peak anonymous memory [0-9]+ MiB, memory[.]peak [0-9]+ MiB$'
  if printf '%s\n' "$line" | grep -E "$figures" >/dev/null; then
    return 0
  fi
  printf '     measure printed: %s\n' "$line"
  return 1
}

# The shell holds a 300 MiB string for a second, so the sampler sees it; reading it costs the shell more on the way.
sees_a_300_mib_string() {
  shows "$(measured sh -c 'text=$(head -c 314572800 /dev/zero | tr "\0" a); sleep 1; echo "${#text}"')" \
    '.*peak anonymous memory \([0-9]*\) MiB.*' 300 800
}

sees_little_for_a_command_that_allocates_nothing() {
  shows "$(measured true)" '.*peak anonymous memory \([0-9]*\) MiB.*' 0 50
}

check "the command's exit status is kept" keeps_exit_status
check "the line gives the exit status, the wall time and both memory figures as numbers" prints_every_figure
check "a 300 MiB string shows as 300 to 800 MiB of anonymous memory" sees_a_300_mib_string
check "a command that allocates nothing shows under 50 MiB" sees_little_for_a_command_that_allocates_nothing
finish

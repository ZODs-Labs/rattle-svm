# shellcheck shell=sh
# Sourced by the scripts here that run on the host: how they refuse.

refuse() {
  printf '%s: %s\n' "$(basename "$0")" "$*" >&2
  exit 1
}

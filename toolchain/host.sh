# shellcheck shell=sh
# Sourced by the scripts here that run on the host: how they refuse, the container's limits and platform, outputs.
# shellcheck disable=SC2034
container_cpus=6
container_memory=16g

refuse() {
  printf '%s: %s\n' "$(basename "$0")" "$*" >&2
  exit 1
}

# docker_platform: the platform that docker runs natively, such as linux/arm64. Every build and run names it, so that
# no image variant is chosen by default.
docker_platform() {
  docker version --format '{{.Server.Os}}/{{.Server.Arch}}' 2>/dev/null ||
    refuse "docker did not say which platform it runs: is it running?"
}

# outside_repositories NAME PATH RATTLE: PATH made absolute, or a refusal under the name of its variable NAME if it lies
# inside the Rattle checkout RATTLE or inside this repository. PATH need not exist, but its parent folder must.
outside_repositories() {
  [ -n "$2" ] || refuse "$1 is not set. Set it to a folder outside every repository."
  parent=$(dirname "$2")
  [ -d "$parent" ] || refuse "$1=$2: its parent folder $parent does not exist."
  absolute=$(cd "$parent" && pwd -P)/$(basename "$2")
  [ -d "$absolute" ] && absolute=$(cd "$absolute" && pwd -P)
  ours=$(cd "$(dirname "$0")/.." && pwd -P)
  for repository in "$3" "$ours"; do
    case $absolute/ in
      "$repository"/*) refuse "$1=$2 lies inside the repository $repository. Choose a folder outside it." ;;
    esac
  done
  printf '%s\n' "$absolute"
}

#!/bin/sh
# Shows that the built antt refuses each false proof under false-proofs/ with the words in its file `reason`, and
# accepts the harmless twin beside it, by check-cases. It needs RATTLE_DIR and TOOLCHAIN_OUT, as run-antt does.
set -eu

tests=$(cd "$(dirname "$0")" && pwd -P)
exec "$tests/../check-cases" "$tests/false-proofs"

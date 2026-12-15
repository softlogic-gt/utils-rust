#!/usr/bin/env sh
# Regenerates parity/fixtures from the PHP package, inside Docker.
# Usage: parity/run.sh [case ...]
set -eu

dir=$(cd "$(dirname "$0")" && pwd)

# composer:2 has no intl, which numberSpellout needs; see parity/Dockerfile.
docker build --quiet --tag csgt-utils-parity "$dir" >/dev/null

docker run --rm \
    --user "$(id -u):$(id -g)" \
    --env COMPOSER_HOME=/tmp/composer \
    --volume "$dir":/parity \
    --workdir /parity \
    csgt-utils-parity \
    sh -c 'composer install --quiet --no-interaction --no-progress ${PARITY_COMPOSER_FLAGS:-} && php generate.php "$@"' -- "$@"

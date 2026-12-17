#!/bin/sh
# Applies pending migrations, then starts the server (or runs the command given to the container).
set -e

if [ "$#" -eq 0 ]; then
    ./csgt-starter migrate --force
    exec ./csgt-starter
fi

exec ./csgt-starter "$@"

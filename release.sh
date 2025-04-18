#!/usr/bin/env sh
set -exo pipefail
docker build --cache-from=internal -t tek .
docker run -itu0 -v .:/build -vtek-build-target:/build/target -w/build tek 

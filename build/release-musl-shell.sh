#!/usr/bin/env sh
set -exo pipefail
docker inspect tek:musl || time docker build --cache-from=internal \
  -f build/Dockerfile.musl -t tek:musl .
time docker run \
  --rm -itu0 \
  -v .:/build -w /build \
  -vtek-build-cargo:/home/build/.cargo \
  -vtek-build-target:/build/target \
  -eRUST_JACK_DLOPEN=true \
  tek:musl $@

#!/usr/bin/env sh
set -exo pipefail
docker inspect tek || time docker build --cache-from=internal -t tek .
time docker run \
  -itu0 \
  -v .:/build -w /build \
  -vtek-build-cargo:/home/build/.cargo \
  -vtek-build-target:/build/target \
  -eRUST_JACK_DLOPEN=true \
  tek $@

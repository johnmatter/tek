#!/usr/bin/env sh
set -exo pipefail
docker inspect tek || time docker build --cache-from=internal -t tek .
time docker run \
  -itu0 \
  -v .:/build -w /build \
  -vtek-build-cargo:/home/build/.cargo \
  -vtek-build-target:/build/target \
  -eRUST_JACK_DLOPEN=true \
  tek sh -c "chown -R 1000:1000 /build/target \
    && su build -c 'source ~/.cargo/env \
    && just build-release \
    && cp target/release/tek bin/'"

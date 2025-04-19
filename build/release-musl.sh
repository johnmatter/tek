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
  tek:musl sh -c "chown -R 1000:1000 /build/target \
    && su build -c 'source ~/.cargo/env \
    && just build-release \
    && cp target/release/tek build/'"

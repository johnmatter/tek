FROM docker.io/library/alpine:edge

RUN apk add --no-cache \
  build-base bash tree rustup git just cloc clang20-dev \
  pipewire-jack-dev lilv-dev serd-dev

RUN adduser -Du1000 build

USER 1000

RUN rustup-init -y --profile minimal --default-toolchain nightly \
 && rm -rvf "$HOME/.rustup/roolchains/*/share"

RUN source "$HOME/.cargo/env" \
 && cargo version -vv

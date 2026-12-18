# The image that builds and runs AnTT. It fetches only what is pinned: the base image by digest, and Rust by its dated
# toolchain name; rustup checks each component against the SHA-256 that the toolchain's manifest lists (rustup 1.29.4,
# src/dist/manifestation.rs and src/dist/download.rs).
FROM rust:1.100.1-slim-trixie@sha256:996ea1f6b13cbc7c6af06cca5e109a178aadc9717bfcd58ca64240f9bbc15e7c

ARG RUST_TOOLCHAIN
RUN : "${RUST_TOOLCHAIN:?pass --build-arg RUST_TOOLCHAIN, the channel named in Rattle's antt/rust-toolchain.toml}" \
    && rustup set auto-self-update disable \
    && rustup toolchain install "$RUST_TOOLCHAIN" --profile minimal \
    && rustup set auto-install disable
ENV RUSTUP_TOOLCHAIN=$RUST_TOOLCHAIN

COPY measure /usr/local/bin/measure

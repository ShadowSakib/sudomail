# syntax=docker/dockerfile:1
# Builds and tests Sudomail on Linux in a container: the same steps as the Ubuntu job in
# .github/workflows/ci.yml, for checking a change here without GitHub.
#
#   docker build -f docker/linux-check.Dockerfile -t sudomail-linux-check .
#
# The build fails on the first test that fails, as CI does. No display is needed: the tests
# do not open a window.

FROM ubuntu:24.04

ENV DEBIAN_FRONTEND=noninteractive

# GPUI (X11, Vulkan, fonts), WebKitGTK 4.1 and GTK 3 for the web views, D-Bus, and OpenSSL:
# SQLCipher's C code includes OpenSSL's headers (libssl-dev) even though the library itself is
# built from source with vendored-openssl.
RUN apt-get update \
 && apt-get install -y --no-install-recommends \
      build-essential pkg-config cmake clang perl ca-certificates curl git \
      libxkbcommon-dev libxkbcommon-x11-dev libx11-dev libx11-xcb-dev \
      libxcb1-dev libxcb-shape0-dev libxcb-xfixes0-dev libvulkan-dev \
      libfontconfig-dev libfreetype-dev libssl-dev \
      libwebkit2gtk-4.1-dev libgtk-3-dev libsoup-3.0-dev \
      libjavascriptcoregtk-4.1-dev libdbus-1-dev libzstd-dev \
 && rm -rf /var/lib/apt/lists/*

RUN curl --proto '=https' --tlsv1.2 -sSf https://sh.rustup.rs \
      | sh -s -- -y --default-toolchain stable --profile minimal
ENV PATH=/root/.cargo/bin:$PATH

WORKDIR /app
COPY . .

# Cargo builds GPUI's patched crates from third_party/gpui, made here from the published
# crates and patches/gpui.patch.
RUN bash scripts/gpui-patch.sh sync

# vendored-openssl builds SQLCipher's OpenSSL from source in the container too.
RUN --mount=type=cache,target=/root/.cargo/registry \
    --mount=type=cache,target=/app/target \
    cargo test --features vendored-openssl

# The release binary too (kept in the build cache, not in the final image).
RUN --mount=type=cache,target=/root/.cargo/registry \
    --mount=type=cache,target=/app/target \
    cargo build --release --features vendored-openssl

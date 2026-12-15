#!/bin/sh
# Builds blink's release archives for the Asciiverse catalog in a clean
# container: one archive per target, named blink-<target>.tar.gz (Linux) or
# .zip (Windows), plus SHA256SUMS (hub/catalog/SCHEMA.md, release.source =
# "github"). macOS needs Apple's SDK and is built by the release workflow.
#
#   ./release.sh            -> dist/
#
# Linux builds link glibc dynamically, not static musl: blink loads Vulkan
# (wgpu) and ALSA (src/sound.rs) at runtime, which a static musl binary
# cannot. Debian bullseye's glibc 2.31 keeps them running on distributions
# back to about 2020. Needs ../cine beside this folder, and docker.
set -eu
here=$(cd "$(dirname "$0")" && pwd)
movies=$(dirname "$here")
image=rust:1.93-bullseye
rm -rf "$here/dist"
mkdir -p "$here/dist"
docker run --rm \
  -v "$movies/blink:/w/blink:ro" -v "$movies/cine:/w/cine:ro" -v "$here/dist:/out" \
  -v blink-cargo-registry:/usr/local/cargo/registry -v blink-release-target:/target \
  -e CARGO_TARGET_DIR=/target -e HOST_UID="$(id -u)" -e HOST_GID="$(id -g)" \
  -w /w/blink "$image" sh -euc '
    apt-get update -qq
    apt-get install -y -qq gcc-aarch64-linux-gnu gcc-mingw-w64-x86-64 >/dev/null
    rustup target add aarch64-unknown-linux-gnu x86_64-pc-windows-gnu >/dev/null
    export CARGO_TARGET_AARCH64_UNKNOWN_LINUX_GNU_LINKER=aarch64-linux-gnu-gcc
    for t in x86_64-unknown-linux-gnu aarch64-unknown-linux-gnu x86_64-pc-windows-gnu; do
      cargo build --release --locked --target $t
    done
    for t in x86_64-unknown-linux-gnu aarch64-unknown-linux-gnu x86_64-pc-windows-gnu; do
      s=/tmp/stage-$t; rm -rf $s; mkdir -p $s
      exe=blink; case $t in *windows*) exe=blink.exe;; esac
      cp /target/$t/release/$exe LICENSE README.md $s/
      cp /w/cine/LICENSE $s/LICENSE-cine
      cp /w/cine/assets/JetBrainsMono-OFL.txt $s/
      case $t in
        *windows*) (cd $s && python3 -c "import sys,zipfile,os; z=zipfile.ZipFile(sys.argv[1],\"w\",zipfile.ZIP_DEFLATED); [z.write(f) for f in sorted(os.listdir(\".\"))]" /out/blink-$t.zip);;
        *) tar -czf /out/blink-$t.tar.gz -C $s .;;
      esac
    done
    cd /out && sha256sum blink-* > SHA256SUMS && cat SHA256SUMS
    chown -R "$HOST_UID:$HOST_GID" /out
  '
ls -l "$here/dist"

#!/usr/bin/env bash
# Builds the Android test APK: optimised code, signed with the local debug
# key (~/.android/debug.keystore). Not a store release.
#   tools/make_apk.sh [aarch64-linux-android|x86_64-linux-android] [outdir]
# Needs: ANDROID_HOME (SDK with build-tools 36, platform 36), ANDROID_NDK_ROOT
# (NDK 29),
# a Rust toolchain with the Android target, and `cargo install cargo-apk`.
set -euo pipefail
target="${1:-aarch64-linux-android}"
outdir="${2:-}"
# The build runs from android/: keep a relative output folder relative to here.
if [ -n "$outdir" ]; then mkdir -p "$outdir" && outdir="$(cd "$outdir" && pwd)"; fi
repo="$(cd "$(dirname "$0")/.." && pwd)"
stage="$repo/android/apk-assets"

# Course files, music and 3D models go in as assets; the app copies them out on the
# first start and reads them like the desktop does (content/ stays outside
# the binary).
rm -rf "$stage"
mkdir -p "$stage"
cp -r "$repo/content" "$stage/content"
mkdir -p "$stage/music"
cp "$repo"/assets/music/manifest.json "$repo"/assets/music/*.ogg "$stage/music/"
# 3D models (ritual objects + clothing figures), flat, read at run time.
mkdir -p "$stage/models"
cp "$repo"/assets/3d/*.glb "$repo"/assets/3d/figures/*.glb "$repo"/assets/3d/scenes/*.glb "$stage/models/"
find "$stage" -name '*.md' -delete
(
  cd "$stage"
  echo "# shorashim $(git -C "$repo" rev-parse --short HEAD 2>/dev/null || echo dev) $(date -u +%Y%m%d%H%M%S)"
  find content music models -type f | LC_ALL=C sort
) > "$stage/files.txt.tmp"
mv "$stage/files.txt.tmp" "$stage/files.txt"

cd "$repo/android"
# 16 KB ELF page size: required of new apps that target Android 15+.
flag="-C link-arg=-Wl,-z,max-page-size=16384"
case "$target" in
  aarch64-linux-android)
    export CARGO_TARGET_AARCH64_LINUX_ANDROID_RUSTFLAGS="${CARGO_TARGET_AARCH64_LINUX_ANDROID_RUSTFLAGS:-} $flag"
    ;;
  x86_64-linux-android)
    export CARGO_TARGET_X86_64_LINUX_ANDROID_RUSTFLAGS="${CARGO_TARGET_X86_64_LINUX_ANDROID_RUSTFLAGS:-} $flag"
    ;;
esac
export RUSTFLAGS="${RUSTFLAGS:-} $flag"
cargo apk build --target "$target" --lib
apk="${CARGO_TARGET_DIR:-$repo/android/target}/debug/apk/shorashim.apk"
if [ -n "$outdir" ]; then
  mkdir -p "$outdir"
  cp "$apk" "$outdir/shorashim-${target%%-*}.apk"
  echo "$outdir/shorashim-${target%%-*}.apk"
else
  echo "$apk"
fi

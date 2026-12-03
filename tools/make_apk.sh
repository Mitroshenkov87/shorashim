#!/usr/bin/env bash
# Builds the Android APK: course files, music and 3D models are staged as
# assets; cargo-apk compiles the native library.
#
#   tools/make_apk.sh [aarch64-linux-android|x86_64-linux-android] [outdir]
#       Optimised "dev" profile, signed with the local debug key
#       (~/.android/debug.keystore). Test build, not a store release.
#       The APK is copied to outdir as shorashim-<arch>.apk.
#
#   tools/make_apk.sh --fdroid [target] [outdir]
#       The release build for third-party builders such as F-Droid: it
#       needs no official key. The APK is copied to outdir as
#       Shorashim-Android-arm64.apk, signed only with a throwaway key
#       that the builder replaces.
#
#   tools/make_apk.sh --release [target] [outdir]
#       Release profile, then signed with the official release key
#       (apksigner v2 and v3). Needs:
#         SHORASHIM_RELEASE_KEYSTORE          path to the keystore
#         SHORASHIM_RELEASE_STORE_PASS_FILE   file with the store password
#         SHORASHIM_RELEASE_KEY_PASS_FILE     file with the key password
#         SHORASHIM_RELEASE_KEY_ALIAS         alias (default: shorashim)
#       The APK is copied to outdir as Shorashim-Android-arm64.apk
#       (or Shorashim-Android-x86_64.apk for the emulator target).
#
# Needs: ANDROID_HOME (SDK with build-tools 36, platform 36), ANDROID_NDK_ROOT
# (NDK 29), a Rust toolchain with the Android target, and
# `cargo install cargo-apk`.
set -euo pipefail

release=0
fdroid=0
if [ "${1:-}" = "--release" ]; then
  release=1
  shift
elif [ "${1:-}" = "--fdroid" ]; then
  # Same release build, but not signed with the official key: F-Droid
  # (or anyone else) builds from source and signs the result themselves.
  release=1
  fdroid=1
  shift
fi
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
  # The stamp only has to differ between builds; it is the commit and the
  # commit time (not the build time), so the same source gives the same APK.
  echo "# shorashim $(git -C "$repo" rev-parse --short HEAD 2>/dev/null || echo dev) $(git -C "$repo" show -s --format=%ct HEAD 2>/dev/null || echo 0)"
  find content music models -type f | LC_ALL=C sort
) > "$stage/files.txt.tmp"
mv "$stage/files.txt.tmp" "$stage/files.txt"

cd "$repo/android"
# 16 KB ELF page size: required of new apps that target Android 15+.
flag="-C link-arg=-Wl,-z,max-page-size=16384"
case "$target" in
  aarch64-linux-android)
    export CARGO_TARGET_AARCH64_LINUX_ANDROID_RUSTFLAGS="${CARGO_TARGET_AARCH64_LINUX_ANDROID_RUSTFLAGS:-} $flag"
    abi="arm64"
    ;;
  x86_64-linux-android)
    export CARGO_TARGET_X86_64_LINUX_ANDROID_RUSTFLAGS="${CARGO_TARGET_X86_64_LINUX_ANDROID_RUSTFLAGS:-} $flag"
    abi="x86_64"
    ;;
  *)
    echo "unknown Android target: $target" >&2
    exit 1
    ;;
esac
export RUSTFLAGS="${RUSTFLAGS:-} $flag"
if [ "$release" -eq 1 ]; then
  # Same source, same bytes, wherever it is built: no build paths and no
  # build id in the library.
  rel="-C link-arg=-Wl,--build-id=none --remap-path-prefix=$repo=/build --remap-path-prefix=${CARGO_HOME:-$HOME/.cargo}=/cargo"
  export RUSTFLAGS="$RUSTFLAGS $rel"
  case "$target" in
    aarch64-linux-android) export CARGO_TARGET_AARCH64_LINUX_ANDROID_RUSTFLAGS="${CARGO_TARGET_AARCH64_LINUX_ANDROID_RUSTFLAGS:-} $rel" ;;
    x86_64-linux-android) export CARGO_TARGET_X86_64_LINUX_ANDROID_RUSTFLAGS="${CARGO_TARGET_X86_64_LINUX_ANDROID_RUSTFLAGS:-} $rel" ;;
  esac
fi

if [ "$release" -eq 1 ]; then
  # cargo-apk requires *a* release keystore. Use a throwaway so the official
  # passwords never appear on its command line; we re-sign below.
  throwaway="$(mktemp -d)"
  chmod 700 "$throwaway"
  cleanup_throwaway() { rm -rf "$throwaway"; }
  trap cleanup_throwaway EXIT
  # Do not print this throwaway password; it never leaves this process.
  python3 - "$throwaway" <<'PY'
import secrets, pathlib, sys
p = pathlib.Path(sys.argv[1])
p.joinpath("pass").write_bytes(secrets.token_urlsafe(24).encode("ascii"))
PY
  keytool -genkeypair \
    -keystore "$throwaway/tmp.keystore" \
    -storetype JKS \
    -alias androiddebugkey \
    -keyalg RSA -keysize 2048 -validity 30 \
    -dname "CN=Shorashim Temporary" \
    -storepass:file "$throwaway/pass" \
    -keypass:file "$throwaway/pass" >/dev/null
  export CARGO_APK_RELEASE_KEYSTORE="$throwaway/tmp.keystore"
  export CARGO_APK_RELEASE_KEYSTORE_PASSWORD
  CARGO_APK_RELEASE_KEYSTORE_PASSWORD="$(python3 -c 'import pathlib; print(pathlib.Path("'"$throwaway"'/pass").read_text(), end="")')"
  cargo apk build --release --target "$target" --lib
  apk="${CARGO_TARGET_DIR:-$repo/android/target}/release/apk/shorashim.apk"
  unset CARGO_APK_RELEASE_KEYSTORE_PASSWORD
  cleanup_throwaway
  trap - EXIT

  if [ "$fdroid" -eq 1 ]; then
    dest="${outdir:-$(dirname "$apk")}/Shorashim-Android-${abi}.apk"
    mkdir -p "$(dirname "$dest")"
    cp "$apk" "$dest"
    echo "$dest"
    exit 0
  fi

  : "${SHORASHIM_RELEASE_KEYSTORE:?set SHORASHIM_RELEASE_KEYSTORE to the official release keystore}"
  : "${SHORASHIM_RELEASE_STORE_PASS_FILE:?set SHORASHIM_RELEASE_STORE_PASS_FILE}"
  : "${SHORASHIM_RELEASE_KEY_PASS_FILE:?set SHORASHIM_RELEASE_KEY_PASS_FILE}"
  alias_name="${SHORASHIM_RELEASE_KEY_ALIAS:-shorashim}"

  sdk="${ANDROID_HOME:-${ANDROID_SDK_ROOT:-}}"
  if [ -z "$sdk" ]; then
    echo "ANDROID_HOME is not set" >&2
    exit 1
  fi
  apksigner=""
  zipalign=""
  for ver in 36.1.0 36.0.0 35.0.0 34.0.0; do
    if [ -x "$sdk/build-tools/$ver/apksigner" ]; then
      apksigner="$sdk/build-tools/$ver/apksigner"
      zipalign="$sdk/build-tools/$ver/zipalign"
      break
    fi
  done
  if [ -z "$apksigner" ]; then
    echo "apksigner not found under $sdk/build-tools" >&2
    exit 1
  fi

  if [ -n "$outdir" ]; then
    mkdir -p "$outdir"
    dest="$outdir/Shorashim-Android-${abi}.apk"
  else
    dest="${apk%.apk}-signed.apk"
  fi

  # Re-sign with the official key, v2 and v3. Passwords come from files, not argv.
  set +x
  "$apksigner" sign \
    --ks "$SHORASHIM_RELEASE_KEYSTORE" \
    --ks-pass "file:$SHORASHIM_RELEASE_STORE_PASS_FILE" \
    --ks-key-alias "$alias_name" \
    --key-pass "file:$SHORASHIM_RELEASE_KEY_PASS_FILE" \
    --v1-signing-enabled true \
    --v2-signing-enabled true \
    --v3-signing-enabled true \
    --out "$dest" \
    "$apk"

  # Verify schemes and print only the certificate SHA-256 digest.
  verify_out="$("$apksigner" verify --verbose --print-certs "$dest")"
  echo "$verify_out" | grep -E 'Verified using v2 scheme.*true' >/dev/null     && echo "$verify_out" | grep -E 'Verified using v3 scheme.*true' >/dev/null || {
    echo "release APK did not verify with both v2 and v3" >&2
    exit 1
  }
  echo "$verify_out" | grep -E 'Verified using (v2|v3) scheme' 
  digest="$(printf '%s\n' "$verify_out" | grep 'SHA-256 digest:' | head -n1 | sed 's/.*SHA-256 digest: *//')"
  if [ -z "$digest" ]; then
    echo "could not read certificate SHA-256 digest" >&2
    exit 1
  fi
  echo "apksigner certificate SHA-256 digest: $digest"
  echo "$dest"
else
  cargo apk build --target "$target" --lib
  apk="${CARGO_TARGET_DIR:-$repo/android/target}/debug/apk/shorashim.apk"
  if [ -n "$outdir" ]; then
    mkdir -p "$outdir"
    cp "$apk" "$outdir/shorashim-${target%%-*}.apk"
    echo "$outdir/shorashim-${target%%-*}.apk"
  else
    echo "$apk"
  fi
fi

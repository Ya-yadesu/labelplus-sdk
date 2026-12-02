#!/usr/bin/env bash
set -euo pipefail

SCRIPT_DIR="$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)"
MACOS_DIR="$(cd "$SCRIPT_DIR/.." && pwd)"
SDK_DIR="$(cd "$MACOS_DIR/.." && pwd)"

HOST_ONLY=0
if [[ "${1:-}" == "--host-only" ]]; then
    HOST_ONLY=1
fi

STAGING_DIR="$(mktemp -d)"
trap 'rm -rf "$STAGING_DIR"' EXIT

HEADERS_DIR="$STAGING_DIR/Headers"
mkdir -p "$HEADERS_DIR"
cp "$SDK_DIR/include/labelplus_sdk.h" "$HEADERS_DIR/labelplus_sdk.h"

LIB_PATH="$STAGING_DIR/liblabelplus_sdk.a"

if [[ "$HOST_ONLY" -eq 1 ]]; then
    HOST_ARCH="$(uname -m)"
    if [[ "$HOST_ARCH" == "arm64" ]]; then
        RUST_TARGET="aarch64-apple-darwin"
    else
        RUST_TARGET="x86_64-apple-darwin"
    fi
    cargo build --manifest-path "$SDK_DIR/Cargo.toml" --release --target "$RUST_TARGET"
    cp "$SDK_DIR/target/$RUST_TARGET/release/liblabelplus_sdk.a" "$LIB_PATH"
else
    cargo build --manifest-path "$SDK_DIR/Cargo.toml" --release --target aarch64-apple-darwin
    cargo build --manifest-path "$SDK_DIR/Cargo.toml" --release --target x86_64-apple-darwin
    lipo -create \
        "$SDK_DIR/target/aarch64-apple-darwin/release/liblabelplus_sdk.a" \
        "$SDK_DIR/target/x86_64-apple-darwin/release/liblabelplus_sdk.a" \
        -output "$LIB_PATH"
fi

OUT_DIR="$MACOS_DIR/Artifacts"
OUT_XCFRAMEWORK="$OUT_DIR/LabelPlusSDKCore.xcframework"
mkdir -p "$OUT_DIR"
rm -rf "$OUT_XCFRAMEWORK"

xcodebuild -create-xcframework \
    -library "$LIB_PATH" \
    -headers "$HEADERS_DIR" \
    -output "$OUT_XCFRAMEWORK"

echo "Created $OUT_XCFRAMEWORK"

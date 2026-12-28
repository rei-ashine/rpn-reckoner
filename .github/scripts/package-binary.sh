#!/usr/bin/env bash
# Builds the release binary for a target and packs it, with README.md and
# LICENSE, into dist/rpn-reckoner-v<version>-<target>.tar.gz (.zip on Windows).
# Usage: package-binary.sh <target>
set -euo pipefail

target="${1:?usage: package-binary.sh <target>}"
version=$(sed -n 's/^version = "\(.*\)"/\1/p' Cargo.toml | head -n 1)
name="rpn-reckoner-v$version-$target"

CARGO_PROFILE_RELEASE_STRIP=true cargo +stable build --release --target "$target"

rm -rf "dist/$name"
mkdir -p "dist/$name"
cp README.md LICENSE "dist/$name/"

case "$target" in
  *-windows-*)
    cp "target/$target/release/rpn-reckoner.exe" "dist/$name/"
    (cd dist && 7z a -bso0 "$name.zip" "$name")
    ;;
  *)
    cp "target/$target/release/rpn-reckoner" "dist/$name/"
    tar -C dist -czf "dist/$name.tar.gz" "$name"
    ;;
esac
rm -rf "dist/$name"
ls -l dist

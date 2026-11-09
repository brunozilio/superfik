#!/usr/bin/env bash
set -euo pipefail
cd "$(dirname "$0")/.."

VERSION="$(cargo metadata --no-deps --format-version 1 | python3 -I -c 'import json, sys; print(next(p["version"] for p in json.load(sys.stdin)["packages"] if p["name"] == "superfik-server"))')"
cargo build --release --locked -p superfik-server -p superfik-native \
  --bin superfik-server --bin superfik-native-worker --bin superfik-session-migrate

NAME="superfik-server-$VERSION-linux-x86_64"
OUT="target/release/bundle/$NAME"
rm -rf "$OUT" && mkdir -p "$OUT/locales"
(
  cd target/release
  cp superfik-server superfik-native-worker superfik-session-migrate \
    libcef.so libvk_swiftshader.so libvulkan.so.1 vk_swiftshader_icd.json icudtl.dat \
    v8_context_snapshot.bin resources.pak chrome_100_percent.pak chrome_200_percent.pak "../../$OUT/"
  cp locales/*.pak "../../$OUT/locales/"
)
install -m 0755 deploy/native-as-runner "$OUT/native-as-runner"
install -m 0644 LICENSE NOTICE "$OUT/"
cargo run -q -p xtask -- notices "$OUT/THIRD_PARTY_NOTICES.md"
strip --strip-unneeded "$OUT/superfik-server" "$OUT/libcef.so" "$OUT/libvk_swiftshader.so"
chmod -R go-w "$OUT"
tar -C target/release/bundle --owner=0 --group=0 --numeric-owner \
  -czf "target/release/bundle/$NAME.tar.gz" "$NAME"
echo "target/release/bundle/$NAME.tar.gz"

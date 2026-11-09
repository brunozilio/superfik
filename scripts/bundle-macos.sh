#!/usr/bin/env bash
# Builds Superfik.app (and a DMG) for macOS.
#
#   scripts/bundle-macos.sh      # release build for the host architecture
#
# Signing: with the project's Developer ID certificate in the keychain the
# app is signed with it and assets/macos/Superfik.provisionprofile (Touch ID
# passkeys); otherwise it is ad-hoc signed and runs locally only. It is
# notarized with the API key in NOTARY_KEY (a .p8 path; NOTARY_KEY_ID,
# NOTARY_ISSUER), else when the `superfik` notarytool profile exists
# (`xcrun notarytool store-credentials superfik`). SUPERFIK_RELEASE=1 (the
# release workflow) fails instead of shipping an unsigned or unnotarized app.
set -euo pipefail

TEAM_ID=F3BSQ3FZTF
PROFILE=assets/macos/Superfik.provisionprofile
NOTARY=superfik
RELEASE="${SUPERFIK_RELEASE:-0}"
ADHOC="${SUPERFIK_ADHOC:-0}"
IDENTITY="Developer ID Application: Bruno Zilio ($TEAM_ID)"
if [[ "$ADHOC" == 1 && "$RELEASE" == 1 ]]; then
  echo "error: SUPERFIK_ADHOC cannot be used for a release" >&2
  exit 1
fi
# SIGN_KEYCHAIN: sign only with the identity in that keychain (the release
# on a self-hosted Mac, whose own keychain a background runner cannot use).
KEYCHAIN_ARGS=()
if [[ -n "${SIGN_KEYCHAIN:-}" ]]; then
  KEYCHAIN_ARGS=(--keychain "$SIGN_KEYCHAIN")
fi
if [[ "$ADHOC" == 1 ]]; then
  IDENTITY=-
elif ! security find-identity -v -p codesigning ${SIGN_KEYCHAIN:+"$SIGN_KEYCHAIN"} | grep -qF "\"$IDENTITY\""; then
  if [[ "$RELEASE" == 1 ]]; then
    echo "error: no '$IDENTITY' in the keychain" >&2
    exit 1
  fi
  IDENTITY=-
fi

ROOT="$(cd "$(dirname "$0")/.." && pwd)"
cd "$ROOT"
if [[ -n "${SUPERFIK_BROWSER_RELEASE_LOCK:-}" ]]; then
  if [[ -n "${CEF_PATH:-}" ]]; then
    echo "error: select either CEF_PATH or SUPERFIK_BROWSER_RELEASE_LOCK" >&2
    exit 1
  fi
  CEF_PATH="$(python3 scripts/fetch_engine.py --lock "$SUPERFIK_BROWSER_RELEASE_LOCK")"
  export CEF_PATH
fi
# Validate explicit custom engines before Cargo can silently download a stock
# distribution for an invalid CEF_PATH. Validate against the selected release pin.
if [[ -n "${CEF_PATH:-}" ]]; then
  CEF_PATH="$(python3 scripts/cef_artifact.py "$CEF_PATH" --lock "${SUPERFIK_BROWSER_RELEASE_LOCK:-native/cef/release.lock.json}" --probe)"
  export CEF_PATH
fi
VERSION="$(sed -n 's/^version = "\(.*\)"/\1/p' Cargo.toml | head -1)"
OUT="$ROOT/target/release/bundle"
APP="$OUT/Superfik.app"

cargo build --release -p superfik-app

rm -rf "$APP" && mkdir -p "$APP/Contents/MacOS" "$APP/Contents/Resources"
cp target/release/superfik "$APP/Contents/MacOS/superfik"
sed "s/__VERSION__/$VERSION/g" assets/macos/Info.plist > "$APP/Contents/Info.plist"
# Browser cards: the Chromium Embedded Framework and its five helpers.
cargo run --quiet -p xtask -- cef-bundle "$APP" superfik

ICONSET="$OUT/Superfik.iconset"
rm -rf "$ICONSET"
cargo run --quiet -p xtask -- iconset "$ICONSET"
iconutil -c icns "$ICONSET" -o "$APP/Contents/Resources/Superfik.icns"
rm -rf "$ICONSET"

# The licence and the attributions of the components of other authors.
cp LICENSE NOTICE THIRD_PARTY_NOTICES.md assets/fonts/OFL.txt assets/fonts/FiraMono-OFL.txt \
  "$APP/Contents/Resources/"
cp crates/superfik-ui/src/icons/LICENSE-hugeicons.md crates/superfik-ui/src/brands/LICENSE-simple-icons.md \
  "$APP/Contents/Resources/"

# Inside out: the framework, each helper, then the app.
if [[ "$IDENTITY" == "-" ]]; then
  echo "Ad-hoc signing (local/CI use only)" >&2
  SIGN=(codesign --force --sign -)
else
  SIGN=(codesign --force --options runtime --timestamp ${KEYCHAIN_ARGS[@]+"${KEYCHAIN_ARGS[@]}"} --sign "$IDENTITY")
fi
CEF="$APP/Contents/Frameworks/Chromium Embedded Framework.framework"
# Notarization checks every Mach-O inside, so the framework's own libraries
# (libEGL, libvulkan, libcef_sandbox…) are signed before the framework.
while IFS= read -r -d '' lib; do
  if file -b "$lib" | grep -q Mach-O; then
    "${SIGN[@]}" "$lib"
  fi
done < <(find "$CEF/Libraries" -type f -print0 2>/dev/null)
"${SIGN[@]}" "$CEF"
for helper in "$APP"/Contents/Frameworks/*Helper*.app; do
  "${SIGN[@]}" --entitlements assets/macos/helper-entitlements.plist "$helper"
done
ENTITLEMENTS="$OUT/entitlements.plist"
if [[ "$IDENTITY" != "-" && -f "$PROFILE" ]]; then
  # Touch ID passkeys need the keychain group, which a provisioning profile
  # (Developer ID, for this bundle id) must grant.
  sed "s/__TEAM_ID__/$TEAM_ID/g" assets/macos/entitlements.plist > "$ENTITLEMENTS"
  cp "$PROFILE" "$APP/Contents/embedded.provisionprofile"
else
  [[ "$IDENTITY" != "-" ]] && echo "warning: no provisioning profile at $PROFILE; Touch ID passkeys disabled" >&2
  sed '/Chromium.s passkey store/,/<\/array>/d' assets/macos/entitlements.plist > "$ENTITLEMENTS"
fi
"${SIGN[@]}" --entitlements "$ENTITLEMENTS" "$APP"
codesign --verify --strict "$APP"

DMG="$OUT/Superfik-$VERSION.dmg"
bash scripts/create-dmg.sh "$APP" "$DMG"
if [[ "$IDENTITY" != "-" ]]; then
  codesign ${KEYCHAIN_ARGS[@]+"${KEYCHAIN_ARGS[@]}"} --sign "$IDENTITY" --timestamp "$DMG"
fi
if [[ "$IDENTITY" == "-" ]]; then
  :
elif [[ -n "${NOTARY_KEY:-}" ]]; then
  # The App Store Connect API key itself (the release on a self-hosted Mac,
  # which leaves the user's keychain alone).
  API=(--key "$NOTARY_KEY" --key-id "$NOTARY_KEY_ID" --issuer "$NOTARY_ISSUER")
  SUBMITTED="$(xcrun notarytool submit "$DMG" "${API[@]}" --wait --output-format json)"
  echo "$SUBMITTED"
  if ! grep -q '"status" *: *"Accepted"' <<<"$SUBMITTED"; then
    # Apple says which file it refused and why.
    ID="$(sed -n 's/.*"id" *: *"\([^"]*\)".*/\1/p' <<<"$SUBMITTED")"
    xcrun notarytool log "$ID" "${API[@]}" >&2 || true
    echo "error: notarization was not accepted" >&2
    exit 1
  fi
  xcrun stapler staple "$DMG"
elif xcrun notarytool history --keychain-profile "$NOTARY" >/dev/null 2>&1; then
  xcrun notarytool submit "$DMG" --keychain-profile "$NOTARY" --wait
  xcrun stapler staple "$DMG"
elif [[ "$RELEASE" == 1 ]]; then
  echo "error: no notarytool profile '$NOTARY'" >&2
  exit 1
else
  echo "warning: no notarytool profile '$NOTARY'; not notarized" >&2
fi

# The update archive (superfik-update): the app, zipped with its signature
# and, once notarized, its stapled ticket.
if [[ "$IDENTITY" != "-" ]] && xcrun stapler validate "$DMG" >/dev/null 2>&1; then
  xcrun stapler staple "$APP" || echo "warning: could not staple the app; the update is notarized online only" >&2
fi
case "$(uname -m)" in
  arm64 | aarch64) UPDATE_ARCH=aarch64 ;;
  x86_64) UPDATE_ARCH=x86_64 ;;
  *) echo "error: unsupported architecture $(uname -m)" >&2; exit 1 ;;
esac
ZIP="$OUT/Superfik-$VERSION-macos-$UPDATE_ARCH.zip"
rm -f "$ZIP"
ditto -c -k --keepParent "$APP" "$ZIP"
echo "Built $APP"
echo "Built $DMG"
echo "Built $ZIP"

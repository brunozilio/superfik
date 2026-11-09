#!/usr/bin/env bash
# Announces a release archive to installed apps (superfik-update): signs it
# with SUPERFIK_UPDATE_KEY (`xtask sign-update`) and attaches the platform's
# manifest, `superfik-<platform>.json`, to the GitHub release beside the
# archive. Apps read `releases/latest/download/superfik-<platform>.json`.
#
#   TAG=v1.2.3 scripts/announce-update.sh <archive> <platform>
#
# The archive must already be attached to the release (the manifest points
# at its download address). MINIMUM, when set, is the version below which
# the update is required. REPOSITORY (owner/name) defaults to
# GITHUB_REPOSITORY. Without the key it warns and stops, so a release never
# fails before that secret exists (a fork publishes with its own key).
set -euo pipefail

ARCHIVE="$1"
PLATFORM="$2"
if [[ -z "${SUPERFIK_UPDATE_KEY:-}" ]]; then
  echo "::warning::SUPERFIK_UPDATE_KEY is not set; $PLATFORM update not announced"
  exit 0
fi
VERSION="${TAG#v}"
FILE="$(basename "$ARCHIVE")"
REPOSITORY="${REPOSITORY:-${GITHUB_REPOSITORY:-brunozilio/superfik}}"
URL="https://github.com/$REPOSITORY/releases/download/$TAG/$FILE"

ASSET="$(cargo run --quiet -p xtask -- sign-update "$ARCHIVE" --version "$VERSION" --platform "$PLATFORM" --url "$URL")"
MANIFEST_DIR="$(mktemp -d)"
trap 'rm -rf "$MANIFEST_DIR"' EXIT
MANIFEST="$MANIFEST_DIR/superfik-$PLATFORM.json"
ASSET="$ASSET" VERSION="$VERSION" MINIMUM="${MINIMUM:-}" TAG="$TAG" REPOSITORY="$REPOSITORY" python3 -I -c '
import json, os, time
print(json.dumps({
    "version": os.environ["VERSION"],
    "minimum": os.environ["MINIMUM"] or None,
    "notes_url": "https://github.com/%s/releases/tag/%s" % (os.environ["REPOSITORY"], os.environ["TAG"]),
    "published_unix": int(time.time()),
    "asset": json.loads(os.environ["ASSET"]),
}))' > "$MANIFEST"
gh release upload "$TAG" "$MANIFEST" --clobber --repo "$REPOSITORY"
echo "Announced $VERSION for $PLATFORM"

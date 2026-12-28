#!/bin/sh
# Build Hex EU+ for this Mac and sign it with your own Apple Development
# certificate. macOS ties Microphone and Accessibility grants to the app's
# signature: an ad-hoc one changes with every build and loses them, while a
# certificate keeps them across rebuilds. Not for distribution.
#
#   scripts/build-local-app.sh                      build, then sign
#   scripts/build-local-app.sh --sign-only [app]    sign an existing bundle
#
# HEX_CODESIGN_IDENTITY picks a certificate when the keychain holds several.
set -eu

root=$(CDPATH= cd -- "$(dirname -- "$0")/.." && pwd)
bundle="$root/target/app/Hex EU+.app"
build=1
if [ "${1:-}" = --sign-only ]; then
  build=0
  bundle=${2:-$bundle}
fi

identity=${HEX_CODESIGN_IDENTITY:-$(security find-identity -v -p codesigning | sed -n 's/^ *[0-9]*) \([0-9A-F]*\) "Apple Development:.*/\1/p' | head -1)}
if [ -z "$identity" ]; then
  echo "No Apple Development certificate found. Create one in Xcode > Settings > Accounts, or set HEX_CODESIGN_IDENTITY." >&2
  exit 1
fi

# pgrep reads a pattern, and the name holds a plus sign.
pattern=$(printf '%s' "$bundle/Contents/MacOS/hex" | sed 's/[][\\.*^$+?(){}|]/\\&/g')
if LC_ALL=C pgrep -f "$pattern" >/dev/null; then
  echo "Quit Hex EU+ first: $bundle is running." >&2
  exit 1
fi

# Homebrew's rustup keeps cargo off the PATH.
if ! command -v cargo >/dev/null; then
  for dir in "$HOME/.cargo/bin" /opt/homebrew/opt/rustup/bin /usr/local/opt/rustup/bin; do
    if [ -x "$dir/cargo" ]; then
      PATH="$dir:$PATH"
      export PATH
      break
    fi
  done
fi

if [ "$build" = 1 ]; then
  HEX_LOCAL_BUILD=1 HEX_RELEASE_UNSIGNED=1 "$root/scripts/build-app.sh" >&2
fi

# Finder metadata on the bundle makes codesign refuse it.
xattr -cr "$bundle"

sign() {
  codesign --force --timestamp=none --options runtime --sign "$identity" "$@"
}
sign "$bundle/Contents/Library/HexMicrophone.driver"
sign --identifier anomaly.hex.s.scrawl-helper "$bundle/Contents/MacOS/scrawl-helper"
# macOS may put the metadata back on a fresh bundle meanwhile: clear and retry.
tries=1
until sign --entitlements "$root/.github/release/hex.entitlements" "$bundle" &&
  codesign --verify --deep --strict "$bundle"; do
  [ "$tries" -lt 5 ] || exit 1
  tries=$((tries + 1))
  sleep 1
  xattr -cr "$bundle"
done
echo "$bundle"

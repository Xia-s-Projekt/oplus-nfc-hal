#!/usr/bin/env bash
# Package prebuilt AArch64 ODM release archive for OPlus NFC HALs.
set -euo pipefail

W=$(cd "$(dirname "$0")/.." && pwd)
BUILD="$W/build"
STAGE="$BUILD/staging"
OUT="$W/rust/target/aarch64-linux-android/release"
ZIP_NAME="oplus-nfc-odm.zip"

[ -f "$OUT/vendor.oplus.hardware.nfc_aidl-service" ] || { echo "ERROR: build artifacts missing. Run scripts/build_rust.sh first."; exit 1; }
[ -f "$OUT/vendor.oplus.hardware.nfcExtns-service" ] || { echo "ERROR: build artifacts missing. Run scripts/build_rust.sh first."; exit 1; }

rm -rf "$STAGE" "$W/$ZIP_NAME"
mkdir -p "$STAGE/odm/bin/hw"
mkdir -p "$STAGE/odm/etc/init"
mkdir -p "$STAGE/odm/etc/vintf/manifest"

# Install binaries
install -m 0755 "$OUT/vendor.oplus.hardware.nfc_aidl-service" "$STAGE/odm/bin/hw/"
install -m 0755 "$OUT/vendor.oplus.hardware.nfcExtns-service" "$STAGE/odm/bin/hw/"

# Install init rc and vintf manifests
install -m 0644 "$W/scripts/vendor.oplus.hardware.nfc_aidl-service.rc" "$STAGE/odm/etc/init/"
install -m 0644 "$W/scripts/vendor.oplus.hardware.nfcExtns-service.rc" "$STAGE/odm/etc/init/"
install -m 0644 "$W/scripts/manifest_oplus_nfc_aidl.xml" "$STAGE/odm/etc/vintf/manifest/"
install -m 0644 "$W/scripts/manifest_oplus_nfcExtns.xml" "$STAGE/odm/etc/vintf/manifest/"

echo "=== Creating $ZIP_NAME ==="
(cd "$STAGE" && zip -r -9 "$W/$ZIP_NAME" odm)

rm -rf "$STAGE"

echo "Release package created: $W/$ZIP_NAME"
sha256sum "$W/$ZIP_NAME"
unzip -l "$W/$ZIP_NAME"

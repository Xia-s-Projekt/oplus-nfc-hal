#!/usr/bin/env bash
# Stage rebuilt OPlus NFC & NFC Extensions HALs into an unpacked vendor tree.
set -euo pipefail

W=$(cd "$(dirname "$0")/.." && pwd)
ROM_TREE="${ROM_TREE:-/mnt/project/RomTools/ROM_WORKDIR/oos/erofs}"
VENDOR="$ROM_TREE/vendor"
RELEASE="$W/rust/target/aarch64-linux-android/release"
BACKUP="$W/build/backup"

mkdir -p "$BACKUP"

for bin in vendor.oplus.hardware.nfc_aidl-service vendor.oplus.hardware.nfcExtns-service; do
    src="$RELEASE/$bin"
    [ -f "$src" ] || src="$W/release/$bin"
    [ -f "$src" ] || { echo "ERROR: $src not found. Run scripts/build_rust.sh first."; exit 1; }

    dst="$VENDOR/bin/hw/$bin"
    if [ -f "$dst" ] && [ ! -f "$BACKUP/$bin" ]; then
        echo "Backing up $bin -> build/backup/"
        cp -p "$dst" "$BACKUP/$bin"
    fi

    echo "Staging $bin -> $dst"
    install -m 0755 "$src" "$dst"
done

echo "=== Staging Complete ==="
ls -la "$VENDOR/bin/hw/vendor.oplus.hardware.nfc_aidl-service" "$VENDOR/bin/hw/vendor.oplus.hardware.nfcExtns-service"

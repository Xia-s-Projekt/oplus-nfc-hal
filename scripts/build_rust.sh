#!/usr/bin/env bash
# Build the Rust OPlus NFC and NFC Extensions AIDL HALs for aarch64 Android.
set -euo pipefail

ANDROID_NDK_HOME="${ANDROID_NDK_HOME:-/home/ryanistr/android-ndk-r27c}"
ROM_TREE="${ROM_TREE:-/mnt/project/RomTools/ROM_WORKDIR/oos/erofs}"

W=$(cd "$(dirname "$0")/.." && pwd)
cd "$W/rust"

NDK="$ANDROID_NDK_HOME/toolchains/llvm/prebuilt/linux-x86_64"
LIBBINDER_NDK=${LIBBINDER_NDK:-"$ROM_TREE/system/system/lib64/libbinder_ndk.so"}

[ -f "$LIBBINDER_NDK" ] || { echo "ERROR: $LIBBINDER_NDK does not exist"; exit 1; }

export CARGO_TARGET_AARCH64_LINUX_ANDROID_LINKER="$NDK/bin/aarch64-linux-android35-clang"
export CARGO_TARGET_AARCH64_LINUX_ANDROID_RUSTFLAGS="\
-C link-arg=-Wl,--no-undefined \
-C link-arg=-Wl,-z,relro,-z,now \
-C link-arg=-Wl,--build-id=none \
-C link-arg=-llog \
-C link-arg=-ldl \
-C link-arg=$LIBBINDER_NDK"

echo "=== Building oplus-nfc crates ==="
cargo build --release --target aarch64-linux-android --bins

OUT="target/aarch64-linux-android/release"

"$NDK/bin/llvm-strip" --strip-unneeded "$OUT/nfc_service" -o "$OUT/vendor.oplus.hardware.nfc_aidl-service"
"$NDK/bin/llvm-strip" --strip-unneeded "$OUT/nfcextns_service" -o "$OUT/vendor.oplus.hardware.nfcExtns-service"

echo
echo "=== Verification ==="
for bin in "$OUT/vendor.oplus.hardware.nfc_aidl-service" "$OUT/vendor.oplus.hardware.nfcExtns-service"; do
    echo "--- $(basename "$bin") ---"
    ls -la "$bin"
    "$NDK/bin/llvm-readelf" -d "$bin" | grep NEEDED
done

echo
"$NDK/bin/llvm-strings" "$OUT/vendor.oplus.hardware.nfc_aidl-service" | grep -c '0cb837fe7b895e8d294b19622baae77f0e377bda' >/dev/null && echo "IOplusNfc hash present"
"$NDK/bin/llvm-strings" "$OUT/vendor.oplus.hardware.nfcExtns-service" | grep -c '7315cc2a1bd9a2d5ad60fc9763adc46e0734a15d' >/dev/null && echo "INfcExtns hash present"
echo "BUILD_OK"

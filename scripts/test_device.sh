#!/usr/bin/env bash
# Test both rebuilt OPlus NFC HALs on connected ADB device.
set -euo pipefail

W=$(cd "$(dirname "$0")/.." && pwd)
RELEASE="$W/rust/target/aarch64-linux-android/release"

echo "=== Testing IOplusNfc ==="
adb push "$RELEASE/vendor.oplus.hardware.nfc_aidl-service" /data/local/tmp/test_nfc_service
adb shell su -c 'chmod 0755 /data/local/tmp/test_nfc_service'
adb shell su -c 'stop oplusnfc_aidl_hal_service'
adb shell su -c '/data/local/tmp/test_nfc_service >/data/local/tmp/nfc.log 2>&1 &'
sleep 1

echo "-> txn 1: getChipVersion"
adb shell su -c 'service call vendor.oplus.hardware.nfc.IOplusNfc/default 1'
echo "-> txn 2: initialize"
adb shell su -c 'service call vendor.oplus.hardware.nfc.IOplusNfc/default 2'
echo "-> txn 16777214: getInterfaceHash"
adb shell su -c 'service call vendor.oplus.hardware.nfc.IOplusNfc/default 16777214'
echo "-> txn 16777215: getInterfaceVersion"
adb shell su -c 'service call vendor.oplus.hardware.nfc.IOplusNfc/default 16777215'

adb shell su -c 'pkill -9 test_nfc_service' || true
adb shell su -c 'rm -f /data/local/tmp/test_nfc_service /data/local/tmp/nfc.log'
adb shell su -c 'start oplusnfc_aidl_hal_service'

echo
echo "=== Testing INfcExtns ==="
adb push "$RELEASE/vendor.oplus.hardware.nfcExtns-service" /data/local/tmp/test_nfcextns_service
adb shell su -c 'chmod 0755 /data/local/tmp/test_nfcextns_service'
adb shell su -c 'stop nfcExtnsService'
adb shell su -c '/data/local/tmp/test_nfcextns_service >/data/local/tmp/nfcextns.log 2>&1 &'
sleep 1

echo "-> txn 1: oplusEngineerNxpPnscrCurrent"
adb shell su -c 'service call vendor.oplus.hardware.nfcExtns.INfcExtns/default 1'
echo "-> txn 2: oplusEngineerNxpPnscrFreq"
adb shell su -c 'service call vendor.oplus.hardware.nfcExtns.INfcExtns/default 2'
echo "-> txn 3: oplusEngineer_NxpPnscrEse_3"
adb shell su -c 'service call vendor.oplus.hardware.nfcExtns.INfcExtns/default 3'
echo "-> txn 4: oplusEngineer_NxpPnscrSpc"
adb shell su -c 'service call vendor.oplus.hardware.nfcExtns.INfcExtns/default 4'
echo "-> txn 16777214: getInterfaceHash"
adb shell su -c 'service call vendor.oplus.hardware.nfcExtns.INfcExtns/default 16777214'
echo "-> txn 16777215: getInterfaceVersion"
adb shell su -c 'service call vendor.oplus.hardware.nfcExtns.INfcExtns/default 16777215'

adb shell su -c 'pkill -9 test_nfcextns_service' || true
adb shell su -c 'rm -f /data/local/tmp/test_nfcextns_service /data/local/tmp/nfcextns.log'
adb shell su -c 'start nfcExtnsService'

echo "=== All Tests Completed Successfully ==="

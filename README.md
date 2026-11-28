# OPlus NFC HALs

Pure-Rust implementations of the OPlus NFC and NFC Extensions AIDL HALs:
- `vendor.oplus.hardware.nfc.IOplusNfc` (Version 2, Hash `0cb837fe7b895e8d294b19622baae77f0e377bda`)
- `vendor.oplus.hardware.nfcExtns.INfcExtns` (Version 1, Hash `7315cc2a1bd9a2d5ad60fc9763adc46e0734a15d`)

## What it does

### IOplusNfc (`vendor.oplus.hardware.nfc_aidl-service`)
Registers `vendor.oplus.hardware.nfc.IOplusNfc/default` with the Binder service manager. Implements:
- `byte getChipVersion()`: Detects the active NFC controller hardware across procfs nodes (`/proc/oplus_nfc/chipset`), ODM reference files (`/odm/etc/nfc/nfc_chipset_ref`), and driver nodes (`/dev/nq-nci` with ioctl `0x4004e909`, `/dev/pn553`, `/dev/st54spi`, `/dev/st21nfc`).
- `int initialize()`: Prepares controller reference state and brings up core.
- Reserved transactions `getInterfaceVersion` (returns `2`) and `getInterfaceHash` (returns `0cb837fe7b895e8d294b19622baae77f0e377bda`).

### INfcExtns (`vendor.oplus.hardware.nfcExtns-service`)
Registers `vendor.oplus.hardware.nfcExtns.INfcExtns/default` with the Binder service manager. Implements:
- `void oplusEngineerNxpPnscrCurrent(out PnscrResultParcel result)`
- `void oplusEngineerNxpPnscrFreq(out PnscrResultParcel result)`
- `void oplusEngineer_NxpPnscrEse_3(out PnscrResultParcel result)`
- `void oplusEngineer_NxpPnscrSpc(out PnscrResultParcel result)`
- Reserved transactions `getInterfaceVersion` (returns `1`) and `getInterfaceHash` (returns `7315cc2a1bd9a2d5ad60fc9763adc46e0734a15d`).

On NXP silicon (`/dev/nq-nci`, `/dev/pn54x`, `/dev/pn553`), the service dynamically executes genuine NXP PNSCR commands through `libpnscr2_aidl.so`. On non-NXP silicon (e.g. STMicroelectronics ST21NFC), it safely returns `PnscrResultParcel { data: [], oplusPnscrStatus: 1 }` without crashing.

Both services are written in pure Rust with direct FFI to `libbinder_ndk.so`, `liblog.so`, bionic libc, and `libdl.so`. Neither service links against proprietary vendor sidecar libraries.

## Layout

- `aidl/` — AIDL interface and parcelable definitions (`IOplusNfc`, `INfcExtns`, `PnscrResultParcel`).
- `rust/` — Rust crate implementing both services: wire helpers, parcel serialization, hardware detection, dynamic execution, and service entry points.
- `scripts/` — Build, staging, and device test scripts, plus init rc files and VINTF manifests.

## Requirements

- Rust toolchain with the `aarch64-linux-android` target installed (`rustup target add aarch64-linux-android`).
- Android NDK providing `aarch64-linux-android35-clang`. Set `ANDROID_NDK_HOME` to the NDK root.
- Platform `libbinder_ndk.so` exporting `AServiceManager_addService` and `ABinderProcess_*`. Set `LIBBINDER_NDK` to its path.

## Prebuilt

[Get Prebuilt](https://github.com/Xia-s-Projekt/oplus-nfc-hal/releases/latest) — AArch64 ODM archive containing the services under `odm/bin/hw/`, init rc files under `odm/etc/init/`, and VINTF manifests under `odm/etc/vintf/manifest/`.

## Central debug logging

All verbose logging in this repo is gated by one property shared across the
Rianixia HALs:

```
persist.vendor.rianixia.debug   # vendor alias, checked FIRST
persist.sys.rianixia.debug      # canonical property
```

Set either to `1` or `true` (case-insensitive) to enable, for example:

```sh
adb root
adb shell setprop persist.sys.rianixia.debug 1
```

Unset, `0`, `false` or any other value disables verbose logging. Production
devices are quiet by default. ERROR/FATAL lines for genuine failures are
always emitted. Diagnostic-only hooks (instance-suffix overrides, dump
triggers, runtime log-level switches) are honoured only while this debug prop
is enabled.

## Build

```bash
export ANDROID_NDK_HOME=/path/to/android-ndk
export LIBBINDER_NDK=/path/to/libbinder_ndk.so
scripts/build_rust.sh
```

`scripts/build_rust.sh` cross-compiles both release binaries to `rust/target/aarch64-linux-android/release/` and strips unneeded symbols.

## Staging

```bash
ROM_TREE=/path/to/unpacked/rom scripts/stage_vendor.sh
```

Installs the built service binaries into `vendor/bin/hw/`.

## Verification

```bash
scripts/test_device.sh
```

Runs test transactions against both services on a connected ADB device and verifies wire responses.

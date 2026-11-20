// OPlus NFC AIDL interface — recovered from the shipped artifacts.
//
// Wire evidence (all three sources agree):
//   * the shipped sidecar's own client code
//     (lib64/vendor.oplus.hardware.nfc_aidl-V2-ndk_platform.so,
//      BpOplusNfc::getChipVersion / ::initialize) sends transaction 1 / 2 and
//     reads the reply with AParcel_readByte / AParcel_readInt32 — i.e. the
//     reply parcel is [status header][1 byte] and [status header][1 int32];
//   * the consumer's AIDL stub (NfcNci.apk, classes2.dex,
//     vendor/oplus/hardware/nfc/IOplusNfc$Stub$Proxy) uses transaction 1 / 2
//     and Parcel.readByte() / Parcel.readInt();
//   * the consumer's HIDL V1_0 stub uses the same byte result.
//
// So the interface is two argument-less methods whose results are a byte and
// an int. The consumer's Java stub is generated from version 1
// (HASH 0a443c07…, VERSION 1) while the shipped HAL is version 2
// (hash 0cb837fe…, VINTF <version>2</version>); no client enforces those
// constants, and the transaction codes and parcel layout are identical in
// both, which is why the version-1 client talks to the version-2 service
// without trouble.
package vendor.oplus.hardware.nfc;

interface IOplusNfc {
    /** Chip version as reported by the NFC driver. */
    byte getChipVersion();

    /** Bring the NFC core up. Returns 0 on success. */
    int initialize();
}

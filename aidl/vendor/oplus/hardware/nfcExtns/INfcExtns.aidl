package vendor.oplus.hardware.nfcExtns;

import vendor.oplus.hardware.nfcExtns.PnscrResultParcel;

interface INfcExtns {
    void oplusEngineerNxpPnscrCurrent(out PnscrResultParcel result);
    void oplusEngineerNxpPnscrFreq(out PnscrResultParcel result);
    void oplusEngineer_NxpPnscrEse_3(out PnscrResultParcel result);
    void oplusEngineer_NxpPnscrSpc(out PnscrResultParcel result);
}

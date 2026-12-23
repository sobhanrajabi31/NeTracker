#define WIN32_LEAN_AND_MEAN
#define NOMINMAX

#include <winsock2.h>
#include <windows.h>
#include <fwpmu.h>
#include <commdlg.h>
#include <sddl.h>
#include <shobjidl.h>

#include <cstdint>
#include <string>
#include <vector>

static HANDLE focus_engine = nullptr;

// {6E2B7A14-4C91-4B8F-9A2E-1C7D5E8B3F10}
static const GUID FOCUS_SUBLAYER_GUID = {
    0x6e2b7a14, 0x4c91, 0x4b8f,
    { 0x9a, 0x2e, 0x1c, 0x7d, 0x5e, 0x8b, 0x3f, 0x10 }
};

static uint32_t add_permit_loopback(HANDLE engine, const GUID& layer_key) {
    FWPM_FILTER0 filter = {};
    FWPM_FILTER_CONDITION0 cond = {};

    cond.fieldKey = FWPM_CONDITION_FLAGS;
    cond.matchType = FWP_MATCH_FLAGS_ALL_SET;
    cond.conditionValue.type = FWP_UINT32;
    cond.conditionValue.uint32 = FWP_CONDITION_FLAG_IS_LOOPBACK;

    filter.layerKey = layer_key;
    filter.subLayerKey = FOCUS_SUBLAYER_GUID;
    filter.displayData.name = const_cast<wchar_t*>(L"NeTracker Focus Permit Loopback");
    filter.action.type = FWP_ACTION_PERMIT;
    filter.weight.type = FWP_UINT8;
    filter.weight.uint8 = 15;
    filter.filterCondition = &cond;
    filter.numFilterConditions = 1;

    UINT64 id = 0;
    return FwpmFilterAdd0(engine, &filter, nullptr, &id);
}

static uint32_t add_permit_protocol(HANDLE engine, const GUID& layer_key, uint8_t protocol) {
    FWPM_FILTER0 filter = {};
    FWPM_FILTER_CONDITION0 cond = {};

    cond.fieldKey = FWPM_CONDITION_IP_PROTOCOL;
    cond.matchType = FWP_MATCH_EQUAL;
    cond.conditionValue.type = FWP_UINT8;
    cond.conditionValue.uint8 = protocol;

    filter.layerKey = layer_key;
    filter.subLayerKey = FOCUS_SUBLAYER_GUID;
    filter.displayData.name = const_cast<wchar_t*>(L"NeTracker Focus Permit Protocol");
    filter.action.type = FWP_ACTION_PERMIT;
    filter.weight.type = FWP_UINT8;
    filter.weight.uint8 = 15;
    filter.filterCondition = &cond;
    filter.numFilterConditions = 1;

    UINT64 id = 0;
    return FwpmFilterAdd0(engine, &filter, nullptr, &id);
}

static void add_permit_dnscache(HANDLE engine, const GUID (&layers)[4]) {
    const wchar_t* account = L"NT SERVICE\\Dnscache";
    DWORD sid_size = 0;
    DWORD domain_size = 0;
    SID_NAME_USE use = SidTypeUnknown;
    LookupAccountNameW(nullptr, account, nullptr, &sid_size, nullptr, &domain_size, &use);
    if (sid_size == 0) {
        return;
    }

    std::vector<uint8_t> sid_buf(sid_size);
    std::vector<wchar_t> domain_buf(domain_size + 1, 0);
    if (!LookupAccountNameW(
            nullptr,
            account,
            sid_buf.data(),
            &sid_size,
            domain_buf.data(),
            &domain_size,
            &use)) {
        return;
    }

    LPWSTR sid_str = nullptr;
    if (!ConvertSidToStringSidW(sid_buf.data(), &sid_str) || !sid_str) {
        return;
    }

    std::wstring sddl = L"O:SYG:SYD:(A;;CCRC;;;";
    sddl += sid_str;
    sddl += L")";
    LocalFree(sid_str);

    PSECURITY_DESCRIPTOR sd = nullptr;
    ULONG sd_size = 0;
    if (!ConvertStringSecurityDescriptorToSecurityDescriptorW(
            sddl.c_str(),
            SDDL_REVISION_1,
            &sd,
            &sd_size) || !sd || sd_size == 0) {
        return;
    }

    FWP_BYTE_BLOB blob = {};
    blob.size = sd_size;
    blob.data = reinterpret_cast<UINT8*>(sd);

    for (int i = 0; i < 4; ++i) {
        FWPM_FILTER0 filter = {};
        FWPM_FILTER_CONDITION0 cond = {};

        cond.fieldKey = FWPM_CONDITION_ALE_USER_ID;
        cond.matchType = FWP_MATCH_EQUAL;
        cond.conditionValue.type = FWP_SECURITY_DESCRIPTOR_TYPE;
        cond.conditionValue.sd = &blob;

        filter.layerKey = layers[i];
        filter.subLayerKey = FOCUS_SUBLAYER_GUID;
        filter.displayData.name = const_cast<wchar_t*>(L"NeTracker Focus Permit Dnscache");
        filter.action.type = FWP_ACTION_PERMIT;
        filter.weight.type = FWP_UINT8;
        filter.weight.uint8 = 15;
        filter.filterCondition = &cond;
        filter.numFilterConditions = 1;

        UINT64 id = 0;
        FwpmFilterAdd0(engine, &filter, nullptr, &id);
    }

    LocalFree(sd);
}

static uint32_t add_permit_port(HANDLE engine, const GUID& layer_key, uint16_t port) {
    FWPM_FILTER0 filter = {};
    FWPM_FILTER_CONDITION0 cond = {};

    cond.fieldKey = FWPM_CONDITION_IP_REMOTE_PORT;
    cond.matchType = FWP_MATCH_EQUAL;
    cond.conditionValue.type = FWP_UINT16;
    cond.conditionValue.uint16 = port;

    filter.layerKey = layer_key;
    filter.subLayerKey = FOCUS_SUBLAYER_GUID;
    filter.displayData.name = const_cast<wchar_t*>(L"NeTracker Focus Permit System Port");
    filter.action.type = FWP_ACTION_PERMIT;
    filter.weight.type = FWP_UINT8;
    filter.weight.uint8 = 15;
    filter.filterCondition = &cond;
    filter.numFilterConditions = 1;

    UINT64 id = 0;
    return FwpmFilterAdd0(engine, &filter, nullptr, &id);
}

static uint32_t add_permit_app(HANDLE engine, const GUID& layer_key, FWP_BYTE_BLOB* app_id) {
    FWPM_FILTER0 filter = {};
    FWPM_FILTER_CONDITION0 cond = {};

    cond.fieldKey = FWPM_CONDITION_ALE_APP_ID;
    cond.matchType = FWP_MATCH_EQUAL;
    cond.conditionValue.type = FWP_BYTE_BLOB_TYPE;
    cond.conditionValue.byteBlob = app_id;

    filter.layerKey = layer_key;
    filter.subLayerKey = FOCUS_SUBLAYER_GUID;
    filter.displayData.name = const_cast<wchar_t*>(L"NeTracker Focus Permit App");
    filter.action.type = FWP_ACTION_PERMIT;
    filter.weight.type = FWP_UINT8;
    filter.weight.uint8 = 15;
    filter.filterCondition = &cond;
    filter.numFilterConditions = 1;

    UINT64 id = 0;
    return FwpmFilterAdd0(engine, &filter, nullptr, &id);
}

static uint32_t add_block_all(HANDLE engine, const GUID& layer_key) {
    FWPM_FILTER0 filter = {};
    filter.layerKey = layer_key;
    filter.subLayerKey = FOCUS_SUBLAYER_GUID;
    filter.displayData.name = const_cast<wchar_t*>(L"NeTracker Focus Block All");
    filter.action.type = FWP_ACTION_BLOCK;
    filter.weight.type = FWP_UINT8;
    filter.weight.uint8 = 1;
    filter.numFilterConditions = 0;

    UINT64 id = 0;
    return FwpmFilterAdd0(engine, &filter, nullptr, &id);
}

extern "C" void nt_focus_disable() {
    if (focus_engine != nullptr) {
        FwpmEngineClose0(focus_engine);
        focus_engine = nullptr;
    }
}

extern "C" uint32_t nt_focus_enable(const wchar_t* const* paths, uint32_t count) {
    nt_focus_disable();

    if (count == 0 || paths == nullptr) {
        return ERROR_INVALID_PARAMETER;
    }

    FWPM_SESSION0 session = {};
    // Dynamic session: Windows auto-removes all filters if the process closes or crashes.
    session.flags = FWPM_SESSION_FLAG_DYNAMIC;
    session.displayData.name = const_cast<wchar_t*>(L"NeTracker Focus Mode");

    DWORD status = FwpmEngineOpen0(
        nullptr,
        RPC_C_AUTHN_WINNT,
        nullptr,
        &session,
        &focus_engine
    );
    if (status != ERROR_SUCCESS) {
        focus_engine = nullptr;
        return status;
    }

    FWPM_SUBLAYER0 sublayer = {};
    sublayer.subLayerKey = FOCUS_SUBLAYER_GUID;
    sublayer.displayData.name = const_cast<wchar_t*>(L"NeTracker Focus Sublayer");
    sublayer.weight = 0xFFFF;

    status = FwpmSubLayerAdd0(focus_engine, &sublayer, nullptr);
    if (status != ERROR_SUCCESS && status != FWP_E_ALREADY_EXISTS) {
        nt_focus_disable();
        return status;
    }

    const GUID layers[4] = {
        FWPM_LAYER_ALE_AUTH_CONNECT_V4,
        FWPM_LAYER_ALE_AUTH_CONNECT_V6,
        FWPM_LAYER_ALE_AUTH_RECV_ACCEPT_V4,
        FWPM_LAYER_ALE_AUTH_RECV_ACCEPT_V6,
    };

    // Always allow loopback, ICMPv4/ICMPv6 (Path MTU Discovery), DNS/DoT (53/853),
    // DHCP (67/68/546/547), and the Windows DNS Client service (Dnscache / DoH).
    for (int i = 0; i < 4; ++i) {
        add_permit_loopback(focus_engine, layers[i]);
    }
    add_permit_protocol(focus_engine, layers[0], 1);  // ICMPv4 connect
    add_permit_protocol(focus_engine, layers[2], 1);  // ICMPv4 recv/accept
    add_permit_protocol(focus_engine, layers[1], 58); // ICMPv6 connect
    add_permit_protocol(focus_engine, layers[3], 58); // ICMPv6 recv/accept

    const uint16_t system_ports[6] = { 53, 853, 67, 68, 546, 547 };
    for (int i = 0; i < 4; ++i) {
        for (int p = 0; p < 6; ++p) {
            add_permit_port(focus_engine, layers[i], system_ports[p]);
        }
    }
    add_permit_dnscache(focus_engine, layers);

    uint32_t added_apps = 0;
    for (uint32_t a = 0; a < count; ++a) {
        if (!paths[a]) {
            continue;
        }
        FWP_BYTE_BLOB* app_id = nullptr;
        if (FwpmGetAppIdFromFileName0(paths[a], &app_id) == ERROR_SUCCESS && app_id) {
            for (int i = 0; i < 4; ++i) {
                add_permit_app(focus_engine, layers[i], app_id);
            }
            FwpmFreeMemory0(reinterpret_cast<void**>(&app_id));
            added_apps++;
        }
    }

    if (added_apps == 0) {
        nt_focus_disable();
        return ERROR_FILE_NOT_FOUND;
    }

    for (int i = 0; i < 4; ++i) {
        status = add_block_all(focus_engine, layers[i]);
        if (status != ERROR_SUCCESS) {
            nt_focus_disable();
            return status;
        }
    }

    return ERROR_SUCCESS;
}

extern "C" int nt_pick_exe(uint8_t* out_utf8, int capacity) {
    if (!out_utf8 || capacity <= 0) {
        return 0;
    }

    wchar_t file_buf[4096] = {};
    OPENFILENAMEW ofn = {};
    ofn.lStructSize = sizeof(ofn);
    ofn.lpstrFilter = L"Executables (*.exe)\0*.exe\0All Files (*.*)\0*.*\0";
    ofn.lpstrFile = file_buf;
    ofn.nMaxFile = 4096;
    ofn.Flags = OFN_FILEMUSTEXIST | OFN_PATHMUSTEXIST | OFN_NOCHANGEDIR;
    ofn.lpstrTitle = L"Select application executable";

    if (!GetOpenFileNameW(&ofn)) {
        return 0;
    }

    int len = WideCharToMultiByte(
        CP_UTF8,
        0,
        file_buf,
        -1,
        reinterpret_cast<char*>(out_utf8),
        capacity,
        nullptr,
        nullptr
    );
    return (len > 1) ? (len - 1) : 0;
}

extern "C" int nt_pick_folder(uint8_t* out_utf8, int capacity) {
    if (!out_utf8 || capacity <= 0) {
        return 0;
    }

    HRESULT hr = CoInitializeEx(nullptr, COINIT_APARTMENTTHREADED | COINIT_DISABLE_OLE1DDE);
    bool should_uninit = (hr == S_OK || hr == S_FALSE);

    IFileOpenDialog* dialog = nullptr;
    hr = CoCreateInstance(
        CLSID_FileOpenDialog,
        nullptr,
        CLSCTX_INPROC_SERVER,
        IID_PPV_ARGS(&dialog));
    if (FAILED(hr) || !dialog) {
        if (should_uninit) {
            CoUninitialize();
        }
        return 0;
    }

    DWORD options = 0;
    if (SUCCEEDED(dialog->GetOptions(&options))) {
        dialog->SetOptions(options | FOS_PICKFOLDERS | FOS_FORCEFILESYSTEM | FOS_PATHMUSTEXIST);
    }
    dialog->SetTitle(L"Select game or application folder");

    int out_len = 0;
    if (SUCCEEDED(dialog->Show(nullptr))) {
        IShellItem* item = nullptr;
        if (SUCCEEDED(dialog->GetResult(&item)) && item) {
            PWSTR path = nullptr;
            if (SUCCEEDED(item->GetDisplayName(SIGDN_FILESYSPATH, &path)) && path) {
                int len = WideCharToMultiByte(
                    CP_UTF8,
                    0,
                    path,
                    -1,
                    reinterpret_cast<char*>(out_utf8),
                    capacity,
                    nullptr,
                    nullptr);
                if (len > 1) {
                    out_len = len - 1;
                }
                CoTaskMemFree(path);
            }
            item->Release();
        }
    }

    dialog->Release();
    if (should_uninit) {
        CoUninitialize();
    }
    return out_len;
}

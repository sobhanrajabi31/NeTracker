#define WIN32_LEAN_AND_MEAN
#define NOMINMAX

#include <windows.h>
#include <objbase.h>
#include <evntrace.h>
#include <evntcons.h>

#include <cstdint>
#include <cstring>
#include <vector>
#include <unordered_map>
#include <mutex>
#include <thread>
#include <atomic>

struct Bytes {
    uint64_t down = 0;
    uint64_t up = 0;
};

struct Row {
    uint32_t pid;
    uint32_t padding;
    uint64_t down;
    uint64_t up;
};

static std::mutex guard;
static std::unordered_map<uint32_t, Bytes> counters;

static std::vector<unsigned char> props;

static TRACEHANDLE session = 0;
static TRACEHANDLE consumer =
    INVALID_PROCESSTRACE_HANDLE;

static std::thread listener;

static std::atomic<uint32_t> failure{0};

static wchar_t session_name[] =
    L"NeTracker.Network.7A241B97";

static const GUID TCP_GUID = {
    0x9a280ac0, 0xc8e0, 0x11d1,
    {0x84,0xe2,0x00,0xc0,0x4f,0xb9,0x98,0xa2}
};

static const GUID UDP_GUID = {
    0xbf3a50c5, 0xa9c9, 0x4988,
    {0xa0,0x05,0x2d,0xf0,0xb7,0xc8,0x0f,0x80}
};

static EVENT_TRACE_PROPERTIES* properties() {
    return reinterpret_cast<EVENT_TRACE_PROPERTIES*>(
        props.data()
    );
}

static void WINAPI event_callback(EVENT_RECORD* event) {
    const auto& provider =
        event->EventHeader.ProviderId;

    if (!IsEqualGUID(provider, TCP_GUID) &&
        !IsEqualGUID(provider, UDP_GUID)) {
        return;
    }

    const auto opcode =
        event->EventHeader.EventDescriptor.Opcode;

    const bool sending =
        opcode == 10 || opcode == 26;

    const bool receiving =
        opcode == 11 || opcode == 27;

    if (!sending && !receiving) {
        return;
    }

    if (!event->UserData ||
        event->UserDataLength < 8) {
        return;
    }

    const auto* bytes =
        static_cast<const unsigned char*>(
            event->UserData
        );

    uint32_t pid = 0;
    uint32_t size = 0;

    std::memcpy(&pid, bytes, 4);
    std::memcpy(&size, bytes + 4, 4);

    if (!size) {
        return;
    }

    std::lock_guard<std::mutex> lock(guard);

    auto& entry = counters[pid];

    if (sending) {
        entry.up += size;
    } else {
        entry.down += size;
    }
}

static EVENT_TRACE_PROPERTIES* init_properties(size_t size) {
    props.assign(size, 0);

    auto* p = properties();

    p->Wnode.BufferSize =
        static_cast<ULONG>(size);

    p->Wnode.Flags = WNODE_FLAG_TRACED_GUID;

    p->Wnode.ClientContext = 1;

    CoCreateGuid(&p->Wnode.Guid);

    p->BufferSize = 64;
    p->MinimumBuffers = 8;
    p->MaximumBuffers = 64;
    p->FlushTimer = 1;

    p->LogFileMode =
        EVENT_TRACE_REAL_TIME_MODE |
        EVENT_TRACE_SYSTEM_LOGGER_MODE;

    p->EnableFlags =
        EVENT_TRACE_FLAG_NETWORK_TCPIP;

    p->LoggerNameOffset =
        sizeof(EVENT_TRACE_PROPERTIES);

    return p;
}

extern "C" uint32_t nt_start() {
    failure.store(0);

    const size_t size =
        sizeof(EVENT_TRACE_PROPERTIES) +
        sizeof(session_name) +
        1024;

    auto* p = init_properties(size);

    ULONG result = StartTraceW(
        &session,
        session_name,
        p
    );

    // If a previous instance crashed or was killed via Task Manager, its kernel
    // ETW session stays active (ERROR_ALREADY_EXISTS = 183). Single-instance
    // guarantees no other NeTracker is running, so stop and recreate it.
    if (result == ERROR_ALREADY_EXISTS) {
        std::vector<unsigned char> stop_buf(size, 0);
        auto* stop_p = reinterpret_cast<EVENT_TRACE_PROPERTIES*>(stop_buf.data());
        stop_p->Wnode.BufferSize = static_cast<ULONG>(size);
        stop_p->LoggerNameOffset = sizeof(EVENT_TRACE_PROPERTIES);

        ControlTraceW(
            0,
            session_name,
            stop_p,
            EVENT_TRACE_CONTROL_STOP
        );

        Sleep(50);

        p = init_properties(size);
        result = StartTraceW(
            &session,
            session_name,
            p
        );
    }

    if (result != ERROR_SUCCESS) {
        session = 0;
        return result;
    }

    EVENT_TRACE_LOGFILEW log{};

    log.LoggerName = session_name;

    log.ProcessTraceMode =
        PROCESS_TRACE_MODE_REAL_TIME |
        PROCESS_TRACE_MODE_EVENT_RECORD;

    log.EventRecordCallback = event_callback;

    consumer = OpenTraceW(&log);

    if (consumer == INVALID_PROCESSTRACE_HANDLE) {
        const ULONG error = GetLastError();

        ControlTraceW(
            session,
            nullptr,
            p,
            EVENT_TRACE_CONTROL_STOP
        );

        session = 0;

        return error;
    }

    const auto handle = consumer;

    listener = std::thread([handle] {
        TRACEHANDLE local = handle;

        const ULONG status =
            ProcessTrace(&local, 1, nullptr, nullptr);

        if (status != ERROR_SUCCESS &&
            status != ERROR_CANCELLED) {
            failure.store(status);
        }
    });

    return 0;
}

extern "C" uint32_t nt_status() {
    return failure.load();
}

extern "C" size_t nt_read(
    Row* output,
    size_t capacity
) {
    std::lock_guard<std::mutex> lock(guard);

    size_t count = 0;

    auto it = counters.begin();

    while (it != counters.end() &&
           count < capacity) {

        output[count++] = {
            it->first,
            0,
            it->second.down,
            it->second.up
        };

        it = counters.erase(it);
    }

    return count;
}

extern "C" int nt_name(
    uint32_t pid,
    unsigned char* output,
    int capacity
) {
    HANDLE process = OpenProcess(
        PROCESS_QUERY_LIMITED_INFORMATION,
        FALSE,
        pid
    );

    if (!process) {
        return 0;
    }

    wchar_t path[32768];

    DWORD length = 32768;

    const BOOL ok =
        QueryFullProcessImageNameW(
            process,
            0,
            path,
            &length
        );

    CloseHandle(process);

    if (!ok) {
        return 0;
    }

    DWORD start = 0;

    for (DWORD i = 0; i < length; i++) {
        if (path[i] == L'\\' ||
            path[i] == L'/') {
            start = i + 1;
        }
    }

    return WideCharToMultiByte(
        CP_UTF8,
        0,
        path + start,
        static_cast<int>(length - start),
        reinterpret_cast<char*>(output),
        capacity,
        nullptr,
        nullptr
    );
}

extern "C" void nt_stop() {
    if (session != 0) {
        ControlTraceW(
            session,
            nullptr,
            properties(),
            EVENT_TRACE_CONTROL_STOP
        );

        session = 0;
    }

    if (consumer != INVALID_PROCESSTRACE_HANDLE) {
        CloseTrace(consumer);

        consumer =
            INVALID_PROCESSTRACE_HANDLE;
    }

    if (listener.joinable()) {
        listener.join();
    }
}

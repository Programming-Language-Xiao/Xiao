/* Windows x64 探针。只记录状态、长度和计时。 */
#define WIN32_LEAN_AND_MEAN
#include <windows.h>
#include <assert.h>
#include <inttypes.h>
#include <stddef.h>
#include <stdio.h>
#include <string.h>

typedef struct {
    uint32_t tag;
    union { int64_t integer; void *handle; } payload;
} Slot;
typedef struct { const uint8_t *ptr; size_t len; } Bytes;
typedef struct {
    uint32_t class_tag, kind;
    uint64_t error_id;
    Bytes code, message_id;
    struct { uint64_t start, end; uint8_t present, reserved[7]; } location;
    int32_t exit_code;
    uint32_t stack_depth, param_count;
} ErrorSnapshot;
_Static_assert(sizeof(Slot) == 16 && offsetof(Slot, payload) == 8, "value slot");
_Static_assert(sizeof(ErrorSnapshot) == 88, "error snapshot");

extern int32_t xiao_runtime_env_run_native(int32_t (*)(void), uint64_t, int32_t);
extern int32_t xiao_runtime_env_run_injected(int32_t (*)(void), const uint8_t *, size_t, uint64_t);
extern int32_t xiao_runtime_csprng_read(const Slot *, Slot *, uint64_t);
extern int32_t xiao_runtime_csprng_size(const Slot *, Slot *, uint64_t);
extern int32_t xiao_runtime_csprng_destroy(const Slot *, Slot *, uint64_t);
extern int32_t xiao_runtime_tls_client(const Slot *, const Slot *, const Slot *, Slot *, uint64_t);
extern int32_t xiao_runtime_tls_feed(const Slot *, const Slot *, Slot *, uint64_t);
extern int32_t xiao_runtime_tls_destroy(const Slot *, Slot *, uint64_t);
extern int32_t xiao_runtime_string_new(Bytes, void **);
extern int32_t xiao_runtime_array_new(const Slot *, size_t, void **);
extern Slot xiao_runtime_value_str_owned(void *);
extern Slot xiao_runtime_value_array_owned(void *);
extern void xiao_runtime_value_release_strong(Slot *);
extern int32_t xiao_runtime_error_snapshot(ErrorSnapshot *);
extern int32_t xiao_runtime_error_exit_code(void);
extern void xiao_runtime_error_clear(void);

enum { CLOCK = 2, CRYPTO = 0x100, BOTH = CLOCK | CRYPTO, SENTINEL = 41 };
enum { CLEAR, CANCEL, DEADLINE, CANCEL_THEN_DEADLINE, DEADLINE_THEN_CANCEL };
static const char *const cases[] = {
    "clear", "cancel", "deadline", "cancel-then-deadline", "deadline-then-cancel",
};
static const char nonce[] = "00000000000000000000000000000000";
static const char *cancel_file;
static size_t scenario;
static uint64_t frequency, deadline_ns, cancelled_ns;
static HANDLE entropy_entered, entropy_resume;
static DWORD entropy_thread;
static uint64_t gate_ns, os_call_ns;
static unsigned entropy_calls;

typedef LONG (WINAPI *Entropy)(void *, unsigned char *, ULONG, ULONG);
static Entropy system_entropy;

static uint64_t now_ns(void) {
    LARGE_INTEGER ticks;
    assert(QueryPerformanceCounter(&ticks));
    const uint64_t value = (uint64_t)ticks.QuadPart;
    return value / frequency * UINT64_C(1000000000)
        + value % frequency * UINT64_C(1000000000) / frequency;
}

static void wait_until(uint64_t until) {
    while (now_ns() < until) {
        Sleep(1);
    }
}

static void cancel_run(void) {
    HANDLE file = CreateFileA(cancel_file, GENERIC_WRITE, FILE_SHARE_READ, NULL,
                             CREATE_NEW, FILE_ATTRIBUTE_NORMAL, NULL);
    DWORD count = 0;
    assert(file != INVALID_HANDLE_VALUE);
    assert(WriteFile(file, "1", 1, &count, NULL) && count == 1);
    assert(CloseHandle(file));
    cancelled_ns = now_ns();
}

static void deliver_controls(void) {
    if (scenario == CANCEL || scenario == CANCEL_THEN_DEADLINE) {
        cancel_run();
        assert(!deadline_ns || cancelled_ns < deadline_ns);
    }
    wait_until(deadline_ns);
    if (scenario == DEADLINE_THEN_CANCEL) {
        cancel_run();
        assert(cancelled_ns >= deadline_ns);
    }
}

static DWORD WINAPI control_thread(LPVOID unused) {
    (void)unused;
    assert(WaitForSingleObject(entropy_entered, 5000) == WAIT_OBJECT_0);
    deliver_controls();
    assert(SetEvent(entropy_resume));
    return 0;
}

/* 只替换本探针的链接符号，受控等待后照常调用系统源。 */
static LONG WINAPI gate_entropy(void *provider, unsigned char *buffer, ULONG length, ULONG flags) {
    if (GetCurrentThreadId() != entropy_thread) {
        return system_entropy(provider, buffer, length, flags);
    }
    const uint64_t start = now_ns();
    assert(length == 32 && entropy_calls++ == 0);
    assert(!deadline_ns || start < deadline_ns);
    assert(SetEvent(entropy_entered));
    assert(WaitForSingleObject(entropy_resume, 5000) == WAIT_OBJECT_0);
    const uint64_t os_start = now_ns();
    gate_ns = os_start - start;
    const LONG result = system_entropy(provider, buffer, length, flags);
    os_call_ns = now_ns() - os_start;
    assert(result >= 0 && os_start >= deadline_ns && os_start >= cancelled_ns);
    return result;
}

Entropy __imp_BCryptGenRandom = gate_entropy;

static Slot integer(int64_t value) {
    return (Slot){.tag = 2, .payload.integer = value};
}

static Slot string(const char *text) {
    void *handle = NULL;
    assert(xiao_runtime_string_new((Bytes){(const uint8_t *)text, strlen(text)}, &handle) == 0);
    return xiao_runtime_value_str_owned(handle);
}

static void expect_error(int32_t status, const char *code, int32_t expected, const Slot *out) {
    ErrorSnapshot error = {0};
    assert(status == expected && out->tag == 2 && out->payload.integer == SENTINEL);
    assert(xiao_runtime_error_snapshot(&error) == 0);
    assert(error.code.len == strlen(code) && !memcmp(error.code.ptr, code, error.code.len));
    assert(xiao_runtime_error_exit_code() == (expected == 8 ? 2 : 3));
    xiao_runtime_error_clear();
}

static const char *root_error(void) {
    return cancelled_ns ? "X09-DRIVER-001" : "X09-DRIVER-002";
}

static void consume_secret(Slot *secret) {
    Slot result = {0};
    assert(secret->tag == 24 && xiao_runtime_csprng_size(secret, &result, 0) == 0);
    assert(result.tag == 2 && result.payload.integer == 32);
    assert(xiao_runtime_csprng_destroy(secret, &result, 0) == 0);
    xiao_runtime_value_release_strong(secret);
}

static int32_t entropy_entry(void) {
    entropy_entered = CreateEventW(NULL, FALSE, FALSE, NULL);
    entropy_resume = CreateEventW(NULL, FALSE, FALSE, NULL);
    assert(entropy_entered && entropy_resume);
    HANDLE worker = CreateThread(NULL, 0, control_thread, NULL, 0, NULL);
    assert(worker);

    const Slot count = integer(32);
    Slot out = integer(SENTINEL);
    entropy_thread = GetCurrentThreadId();
    const int32_t status = xiao_runtime_csprng_read(&count, &out, CRYPTO);
    entropy_thread = 0;
    assert(WaitForSingleObject(worker, 5000) == WAIT_OBJECT_0 && entropy_calls == 1);
    assert(CloseHandle(worker) && CloseHandle(entropy_entered) && CloseHandle(entropy_resume));

    const char *code = "OK";
    if (scenario == CLEAR) {
        assert(status == 0);
        consume_secret(&out);
    } else {
        code = root_error();
        expect_error(status, code, 8, &out);
    }
    printf("csprng case=%s cancelled=%d deadline_expired=%d abi_status=%d code=%s published=%d"
           " system_calls=%u gate_ns=%" PRIu64 " os_call_ns=%" PRIu64 "\n",
           cases[scenario], cancelled_ns != 0, deadline_ns != 0, status, code, status == 0,
           entropy_calls, gate_ns, os_call_ns);
    return 0;
}

static int32_t tls_entry(void) {
    Slot host = string("server.xiao.test"), alpn = string("xiao-test/1.0"), session = {0};
    const Slot timeout = integer(100), header = integer(22);
    void *header_array = NULL;
    assert(xiao_runtime_array_new(&header, 1, &header_array) == 0);
    Slot wire = xiao_runtime_value_array_owned(header_array);
    assert(xiao_runtime_tls_client(&host, &alpn, &timeout, &session, BOTH) == 0 && session.tag == 26);
    const uint64_t session_due = now_ns() + UINT64_C(100000000);
    deliver_controls();
    wait_until(session_due);

    Slot out = integer(SENTINEL);
    const int32_t status = xiao_runtime_tls_feed(&session, &wire, &out, BOTH);
    const char *code = scenario == CLEAR ? "TLS_TIMEOUT" : root_error();
    expect_error(status, code, scenario == CLEAR ? 6 : 8, &out);
    const int32_t destroy = xiao_runtime_tls_destroy(&session, &out, 0);
    if (scenario == CLEAR) {
        assert(destroy == 0);
    } else {
        expect_error(destroy, code, 8, &out);
    }
    Slot *slots[] = {&host, &alpn, &session, &wire};
    for (size_t i = 0; i < sizeof(slots) / sizeof(slots[0]); ++i) {
        xiao_runtime_value_release_strong(slots[i]);
    }
    printf("tls-feed case=%s cancelled=%d deadline_expired=%d session_expired=1"
           " abi_status=%d code=%s published=0 destroy_status=%d\n",
           cases[scenario], cancelled_ns != 0, deadline_ns != 0, status, code, destroy);
    return 0;
}

static int32_t retry_entry(void) {
    const Slot count = integer(32);
    Slot out = {0};
    assert(xiao_runtime_csprng_read(&count, &out, CRYPTO) == 0);
    consume_secret(&out);
    puts("csprng retry=new-request same-process size=32 destroyed=1");
    return 0;
}

int main(int argc, char **argv) {
    assert(argc == 5 && !strncmp(argv[1], "--__xiao-run-control=", 21));
    assert(!strcmp(argv[1] + 21, nonce));
    const int csprng = !strcmp(argv[2], "csprng");
    assert(csprng || !strcmp(argv[2], "tls"));
    for (; scenario < sizeof(cases) / sizeof(cases[0]); ++scenario) {
        if (!strcmp(argv[3], cases[scenario])) {
            break;
        }
    }
    assert(scenario < sizeof(cases) / sizeof(cases[0]));
    cancel_file = argv[4];
    assert(GetFileAttributesA(cancel_file) == INVALID_FILE_ATTRIBUTES);
    LARGE_INTEGER ticks_per_second;
    assert(QueryPerformanceFrequency(&ticks_per_second) && ticks_per_second.QuadPart > 0);
    frequency = (uint64_t)ticks_per_second.QuadPart;
    HMODULE bcrypt = LoadLibraryExW(L"bcrypt.dll", NULL, LOAD_LIBRARY_SEARCH_SYSTEM32);
    assert(bcrypt);
    system_entropy = (Entropy)GetProcAddress(bcrypt, "BCryptGenRandom");
    assert(system_entropy);

    assert(SetEnvironmentVariableA("XIAO_INTERNAL_RUN_ENVIRONMENT_NONCE", nonce));
    assert(SetEnvironmentVariableA("XIAO_INTERNAL_RUN_CANCEL_FILE", cancel_file));
    if (scenario != CLEAR && scenario != CANCEL) {
        char field[32];
        deadline_ns = now_ns() + UINT64_C(1000000000);
        assert(snprintf(field, sizeof(field), "%" PRIu64, deadline_ns) > 0);
        assert(SetEnvironmentVariableA("XIAO_INTERNAL_RUN_DEADLINE_NS", field));
    } else {
        assert(SetEnvironmentVariableA("XIAO_INTERNAL_RUN_DEADLINE_NS", NULL));
    }
    assert(xiao_runtime_env_run_native(csprng ? entropy_entry : tls_entry, BOTH, 0) == 0);
    if (csprng) {
        assert(xiao_runtime_env_run_injected(retry_entry, NULL, 0, CRYPTO) == 0);
    }
    if (cancelled_ns) {
        assert(DeleteFileA(cancel_file));
    }
    assert(FreeLibrary(bcrypt));
    return 0;
}

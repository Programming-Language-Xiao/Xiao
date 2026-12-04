/* 仅计数本探针进程中的取时、取熵。运行时字节从不写入证据。 */
#define WIN32_LEAN_AND_MEAN
#include <windows.h>
#include <assert.h>
#include <stddef.h>
#include <stdint.h>
#include <stdio.h>
#include <string.h>

typedef struct {
    uint32_t tag;
    union { uint64_t raw; int64_t integer; void *handle; } payload;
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
enum { CLOCK = 2, CRYPTO = 0x100, BOTH = CLOCK | CRYPTO };

extern int32_t xiao_runtime_csprng_read(const Slot *, Slot *, uint64_t);
extern int32_t xiao_runtime_csprng_size(const Slot *, Slot *, uint64_t);
extern int32_t xiao_runtime_csprng_destroy(const Slot *, Slot *, uint64_t);
extern int32_t xiao_runtime_aead_new_key(const Slot *, Slot *, uint64_t);
extern int32_t xiao_runtime_aead_destroy(const Slot *, Slot *, uint64_t);
extern int32_t xiao_runtime_tls_client(const Slot *, const Slot *, const Slot *, Slot *, uint64_t);
extern int32_t xiao_runtime_tls_feed(const Slot *, const Slot *, Slot *, uint64_t);
extern int32_t xiao_runtime_tls_destroy(const Slot *, Slot *, uint64_t);
extern int32_t xiao_runtime_time_utc_now(const Slot *, Slot *, uint64_t);
extern int32_t xiao_runtime_string_new(Bytes, void **);
extern int32_t xiao_runtime_array_new(const Slot *, size_t, void **);
extern Slot xiao_runtime_value_str_owned(void *);
extern Slot xiao_runtime_value_array_owned(void *);
extern int32_t xiao_runtime_value_copy(const Slot *, Slot *);
extern void xiao_runtime_value_release_strong(Slot *);
extern int32_t xiao_runtime_error_snapshot(ErrorSnapshot *);
extern void xiao_runtime_error_clear(void);

typedef BOOL (WINAPI *ClockProc)(LARGE_INTEGER *);
typedef VOID (WINAPI *WallClockProc)(FILETIME *);
typedef LONG (WINAPI *EntropyProc)(void *, unsigned char *, ULONG, ULONG);
typedef BOOLEAN (WINAPI *LegacyEntropyProc)(void *, ULONG);
static ClockProc real_counter, real_frequency;
static WallClockProc real_wall_clock;
static EntropyProc real_entropy;
static LegacyEntropyProc real_legacy_entropy;
static unsigned counter_reads, frequency_reads, wall_reads, entropy_reads, legacy_entropy_reads;

static BOOL WINAPI count_counter(LARGE_INTEGER *value) {
    ++counter_reads;
    return real_counter(value);
}
static BOOL WINAPI count_frequency(LARGE_INTEGER *value) {
    ++frequency_reads;
    return real_frequency(value);
}
static VOID WINAPI count_wall_clock(FILETIME *value) {
    ++wall_reads;
    real_wall_clock(value);
}
static LONG WINAPI count_entropy(void *provider, unsigned char *buffer, ULONG length, ULONG flags) {
    ++entropy_reads;
    return real_entropy(provider, buffer, length, flags);
}
static BOOLEAN WINAPI count_legacy_entropy(void *buffer, ULONG length) {
    ++legacy_entropy_reads;
    return real_legacy_entropy(buffer, length);
}

/* 链接器只在此可执行文件内解析这些导入。委托真实系统 API。 */
ClockProc __imp_QueryPerformanceCounter = count_counter;
ClockProc __imp_QueryPerformanceFrequency = count_frequency;
WallClockProc __imp_GetSystemTimePreciseAsFileTime = count_wall_clock;
EntropyProc __imp_BCryptGenRandom = count_entropy;
LegacyEntropyProc __imp_SystemFunction036 = count_legacy_entropy;

static void start_observation(void) {
    HMODULE kernel = GetModuleHandleW(L"kernel32.dll");
    HMODULE bcrypt = LoadLibraryExW(L"bcrypt.dll", NULL, LOAD_LIBRARY_SEARCH_SYSTEM32);
    HMODULE advapi = LoadLibraryExW(L"advapi32.dll", NULL, LOAD_LIBRARY_SEARCH_SYSTEM32);
    assert(kernel && bcrypt && advapi);
    real_counter = (ClockProc)GetProcAddress(kernel, "QueryPerformanceCounter");
    real_frequency = (ClockProc)GetProcAddress(kernel, "QueryPerformanceFrequency");
    real_wall_clock = (WallClockProc)GetProcAddress(kernel, "GetSystemTimePreciseAsFileTime");
    real_entropy = (EntropyProc)GetProcAddress(bcrypt, "BCryptGenRandom");
    real_legacy_entropy = (LegacyEntropyProc)GetProcAddress(advapi, "SystemFunction036");
    assert(real_counter && real_frequency && real_wall_clock && real_entropy && real_legacy_entropy);
}

static Slot integer(int64_t value) {
    return (Slot){.tag = 2, .payload.integer = value};
}

static Slot string(const char *text) {
    void *handle = NULL;
    assert(xiao_runtime_string_new((Bytes){(const uint8_t *)text, strlen(text)}, &handle) == 0);
    return xiao_runtime_value_str_owned(handle);
}

static void error_code(const char *wanted) {
    ErrorSnapshot error = {0};
    assert(xiao_runtime_error_snapshot(&error) == 0);
    assert(error.code.len == strlen(wanted) && !memcmp(error.code.ptr, wanted, error.code.len));
    xiao_runtime_error_clear();
}

static void unchanged(const Slot *out) {
    assert(out->tag == 2 && out->payload.integer == 41);
}

static DWORD WINAPI worker(LPVOID value) {
    Slot out = integer(41);
    assert(xiao_runtime_csprng_size(value, &out, 0) == 6);
    error_code("X06-RUNTIME-010");
    unchanged(&out);
    return 0;
}

int main(void) {
    start_observation();
    Slot mode = string("auto"), name = string("server.xiao.test"), alpn = string("");
    Slot milliseconds = string("ms"), wall = {0};
    Slot count = integer(32), deadline = integer(10000), out = integer(41);
    void *empty_handle = NULL;
    assert(xiao_runtime_array_new(NULL, 0, &empty_handle) == 0);
    Slot empty = xiao_runtime_value_array_owned(empty_handle);

    counter_reads = frequency_reads = wall_reads = entropy_reads = legacy_entropy_reads = 0;
    assert(xiao_runtime_csprng_read(&count, &out, 0) == 6);
    error_code("X06-RUNTIME-026");
    unchanged(&out);
    assert(xiao_runtime_aead_new_key(&mode, &out, 0) == 6);
    error_code("X06-RUNTIME-026");
    unchanged(&out);
    const uint64_t rejected[] = {0, CLOCK, CRYPTO};
    for (size_t i = 0; i < sizeof(rejected) / sizeof(rejected[0]); ++i) {
        assert(xiao_runtime_tls_client(&name, &alpn, &deadline, &out, rejected[i]) == 6);
        error_code("X06-RUNTIME-026");
        unchanged(&out);
    }
    assert(counter_reads == 0 && frequency_reads == 0 && wall_reads == 0 && entropy_reads == 0 && legacy_entropy_reads == 0);
    puts("missing capability: csprng.read, aead.new_key, tls.client; monotonic=0 wall=0 entropy=0");

    Slot session = {0}, secret = {0}, key = {0};
    assert(xiao_runtime_csprng_read(&count, &secret, CRYPTO) == 0 && secret.tag == 24);
    assert(xiao_runtime_aead_new_key(&mode, &key, CRYPTO) == 0 && key.tag == 25);
    assert(xiao_runtime_tls_client(&name, &alpn, &deadline, &session, BOTH) == 0 && session.tag == 26);
    assert(xiao_runtime_time_utc_now(&milliseconds, &wall, CLOCK) == 0 && wall.tag == 2);
    assert(counter_reads > 0 && wall_reads > 0 && entropy_reads + legacy_entropy_reads >= 3);
    puts("positive controls: observed monotonic clock, wall clock and entropy; handle tags 24/25/26");
    counter_reads = frequency_reads = wall_reads = entropy_reads = legacy_entropy_reads = 0;
    for (size_t i = 0; i < sizeof(rejected) / sizeof(rejected[0]); ++i) {
        assert(xiao_runtime_tls_feed(&session, &empty, &out, rejected[i]) == 6);
        error_code("X06-RUNTIME-026");
        unchanged(&out);
    }
    assert(counter_reads == 0 && frequency_reads == 0 && wall_reads == 0 && entropy_reads == 0 && legacy_entropy_reads == 0);
    puts("missing capability: tls.feed; monotonic=0 wall=0 entropy=0");

    Slot alias = {0};
    assert(xiao_runtime_value_copy(&secret, &alias) == 0);
    HANDLE thread = CreateThread(NULL, 0, worker, &alias, 0, NULL);
    DWORD status = 1;
    assert(thread && WaitForSingleObject(thread, 30000) == WAIT_OBJECT_0);
    assert(GetExitCodeThread(thread, &status) && status == 0);
    CloseHandle(thread);
    puts("valid handle from another thread: 6 X06-RUNTIME-010, output preserved");

    assert(xiao_runtime_csprng_read(NULL, &out, BOTH) == 1);
    xiao_runtime_error_clear();
    unchanged(&out);
    assert(xiao_runtime_csprng_read(&out, &out, BOTH) == 2);
    xiao_runtime_error_clear();
    unchanged(&out);
    const Slot null_secret = {.tag = 24, .payload.raw = 0};
    assert(xiao_runtime_csprng_size(&null_secret, &out, 0) == 3);
    error_code("X06-RUNTIME-012");
    unchanged(&out);
    assert(xiao_runtime_csprng_size(&count, &out, 0) == 6);
    error_code("X06-RUNTIME-002");
    unchanged(&out);
    puts("C ABI: 0 1 2 3 6, structural and type errors preserve output");

    Slot unit = {0};
    assert(xiao_runtime_csprng_destroy(&secret, &unit, 0) == 0);
    assert(xiao_runtime_csprng_read(&count, &secret, CRYPTO) == 0);
    assert(xiao_runtime_csprng_size(&alias, &out, 0) == 6);
    error_code("X06-RUNTIME-025");
    unchanged(&out);
    assert(xiao_runtime_csprng_destroy(&alias, &unit, 0) == 0);
    assert(xiao_runtime_csprng_size(&secret, &out, 0) == 0 && out.payload.integer == 32);
    puts("stale alias: 6 X06-RUNTIME-025; idempotent destroy; replacement valid");

    assert(xiao_runtime_csprng_destroy(&secret, &unit, 0) == 0);
    assert(xiao_runtime_aead_destroy(&key, &unit, 0) == 0);
    assert(xiao_runtime_tls_destroy(&session, &unit, 0) == 0);
    Slot *slots[] = {&mode, &name, &alpn, &milliseconds, &empty, &alias, &secret, &key, &session};
    for (size_t i = 0; i < sizeof(slots) / sizeof(slots[0]); ++i) {
        xiao_runtime_value_release_strong(slots[i]);
    }
}

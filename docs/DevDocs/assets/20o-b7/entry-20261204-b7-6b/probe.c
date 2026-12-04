/* 直接链接发布 Runtime 的 B7 C ABI 探针。 */
#define _CRT_SECURE_NO_WARNINGS
#include <assert.h>
#include <stddef.h>
#include <stdint.h>
#include <stdio.h>
#include <stdlib.h>
#include <string.h>

typedef struct {
    uint32_t tag;
    union { uint8_t boolean; uint64_t raw; int64_t integer; void *handle; } payload;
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

_Static_assert(sizeof(Slot) == 16 && offsetof(Slot, payload) == 8, "ABI slot");
_Static_assert(sizeof(ErrorSnapshot) == 88, "ABI error");
enum { CLOCK = 2, CRYPTO = 256, GRANTED = CLOCK | CRYPTO };

extern int32_t xiao_runtime_abi_is_compatible(uint32_t, uint32_t);
extern int32_t xiao_runtime_string_new(Bytes, void **);
extern int32_t xiao_runtime_array_new(const Slot *, size_t, void **);
extern int32_t xiao_runtime_array_len(void *, size_t *);
extern Slot xiao_runtime_value_str_owned(void *);
extern Slot xiao_runtime_value_array_owned(void *);
extern int32_t xiao_runtime_value_copy(const Slot *, Slot *);
extern void xiao_runtime_value_release_strong(Slot *);
extern int32_t xiao_runtime_error_snapshot(ErrorSnapshot *);
extern int32_t xiao_runtime_error_exit_code(void);
extern void xiao_runtime_error_clear(void);
extern int32_t xiao_runtime_env_run_native(int32_t (*)(void), uint64_t, int32_t);
extern int32_t xiao_runtime_hash_digest(const Slot *, const Slot *, Slot *, uint64_t);
extern int32_t xiao_runtime_hash_hex_digest(const Slot *, const Slot *, Slot *, uint64_t);
extern int32_t xiao_runtime_hmac_sign(const Slot *, const Slot *, const Slot *, Slot *, uint64_t);
extern int32_t xiao_runtime_hmac_verify(const Slot *, const Slot *, const Slot *, const Slot *, Slot *, uint64_t);
extern int32_t xiao_runtime_csprng_read(const Slot *, Slot *, uint64_t);
extern int32_t xiao_runtime_csprng_size(const Slot *, Slot *, uint64_t);
extern int32_t xiao_runtime_csprng_destroy(const Slot *, Slot *, uint64_t);
extern int32_t xiao_runtime_aead_new_key(const Slot *, Slot *, uint64_t);
extern int32_t xiao_runtime_aead_seal(const Slot *, const Slot *, const Slot *, Slot *, uint64_t);
extern int32_t xiao_runtime_aead_seal_with_nonce(const Slot *, const Slot *, const Slot *, const Slot *, Slot *, uint64_t);
extern int32_t xiao_runtime_aead_open(const Slot *, const Slot *, const Slot *, Slot *, uint64_t);
extern int32_t xiao_runtime_aead_destroy(const Slot *, Slot *, uint64_t);
extern int32_t xiao_runtime_tls_client(const Slot *, const Slot *, const Slot *, Slot *, uint64_t);
extern int32_t xiao_runtime_tls_feed(const Slot *, const Slot *, Slot *, uint64_t);
extern int32_t xiao_runtime_tls_take_output(const Slot *, const Slot *, Slot *, uint64_t);
extern int32_t xiao_runtime_tls_write(const Slot *, const Slot *, Slot *, uint64_t);
extern int32_t xiao_runtime_tls_read(const Slot *, const Slot *, Slot *, uint64_t);
extern int32_t xiao_runtime_tls_eof(const Slot *, Slot *, uint64_t);
extern int32_t xiao_runtime_tls_finish(const Slot *, Slot *, uint64_t);
extern int32_t xiao_runtime_tls_remaining_ms(const Slot *, Slot *, uint64_t);
extern int32_t xiao_runtime_tls_state(const Slot *, Slot *, uint64_t);
extern int32_t xiao_runtime_tls_destroy(const Slot *, Slot *, uint64_t);

static Slot integer(int64_t value) {
    return (Slot){.tag = 2, .payload.integer = value};
}

static Slot string(const char *value) {
    void *handle = NULL;
    assert(xiao_runtime_string_new((Bytes){(const uint8_t *)value, strlen(value)}, &handle) == 0);
    return xiao_runtime_value_str_owned(handle);
}

static Slot array(const Slot *items, size_t len) {
    void *handle = NULL;
    assert(xiao_runtime_array_new(items, len, &handle) == 0);
    return xiao_runtime_value_array_owned(handle);
}

static size_t len(Slot value) {
    size_t size = 0;
    assert(value.tag == 11 && xiao_runtime_array_len(value.payload.handle, &size) == 0);
    return size;
}

static void code(const char *expected) {
    ErrorSnapshot error = {0};
    assert(xiao_runtime_error_snapshot(&error) == 0);
    assert(error.code.len == strlen(expected));
    assert(memcmp(error.code.ptr, expected, error.code.len) == 0);
    xiao_runtime_error_clear();
}

static void release(Slot *slot) {
    xiao_runtime_value_release_strong(slot);
    assert(slot->tag == 0);
}

static int32_t interrupt(void) {
    Slot secret = {0}, output = integer(42);
    const Slot count = integer(32);
    assert(xiao_runtime_csprng_read(&count, &secret, CRYPTO) == 0);
    const char *marker = getenv("XIAO_INTERNAL_RUN_CANCEL_FILE");
    assert(marker != NULL);
    FILE *file = fopen(marker, "wb");
    assert(file != NULL && fputs("cancel", file) >= 0 && fclose(file) == 0);
    assert(xiao_runtime_csprng_destroy(&secret, &output, 0) == 8);
    assert(output.tag == 2 && output.payload.integer == 42);
    assert(xiao_runtime_error_exit_code() == 2);
    code("X09-DRIVER-001");
    release(&secret);
    puts("status=8 code=X09-DRIVER-001 old-output=42 destroy");
    return 2;
}

int main(int argc, char **argv) {
    if (argc == 2 && strncmp(argv[1], "--__xiao-run-control=", 20) == 0) {
        return xiao_runtime_env_run_native(interrupt, GRANTED, 0);
    }
    assert(xiao_runtime_abi_is_compatible(1, 23) == 1);
    assert(xiao_runtime_abi_is_compatible(1, 24) == 1);
    assert(xiao_runtime_abi_is_compatible(1, 25) == 0);

    Slot algorithm = string("sha256"), message = array((Slot[]){integer(97)}, 1);
    Slot empty = array(NULL, 0), nonce = array((Slot[]){
        integer(0), integer(0), integer(0), integer(0), integer(0), integer(0),
        integer(0), integer(0), integer(0), integer(0), integer(0), integer(1),
    }, 12);
    Slot auto_mode = string("auto"), caller_mode = string("caller");
    Slot server = string("example.com"), alpn = string("");
    const Slot count = integer(32), timeout = integer(5000), maximum = integer(16384);
    const Slot forged = {.tag = 24}, wrong = {.tag = 1};
    Slot output = integer(42), secret = {0}, alias = {0}, mac = {0};
    Slot key = {0}, caller = {0}, frame = {0}, tls = {0};

    assert(xiao_runtime_csprng_read(NULL, &output, CRYPTO) == 1);
    code("X06-RUNTIME-012");
    assert(xiao_runtime_csprng_read(&output, &output, CRYPTO) == 2);
    code("X06-RUNTIME-012");
    assert(xiao_runtime_csprng_size(&forged, &output, 0) == 3);
    code("X06-RUNTIME-012");
    assert(xiao_runtime_csprng_read(&wrong, &output, 0) == 6);
    code("X06-RUNTIME-002");
    assert(xiao_runtime_csprng_read(&count, &output, 0) == 6);
    code("X06-RUNTIME-026");
    assert(output.tag == 2 && output.payload.integer == 42);

    assert(xiao_runtime_hash_digest(&algorithm, &message, &output, 0) == 0 && len(output) == 32);
    assert(output.payload.handle != message.payload.handle);
    assert(xiao_runtime_hash_hex_digest(&algorithm, &message, &output, 0) == 0 && output.tag == 8);
    assert(xiao_runtime_csprng_read(&count, &secret, CRYPTO) == 0 && secret.tag == 24);
    assert(xiao_runtime_value_copy(&secret, &alias) == 0);
    assert(xiao_runtime_csprng_size(&alias, &output, 0) == 0 && output.payload.integer == 32);
    assert(xiao_runtime_hmac_sign(&algorithm, &secret, &message, &mac, 0) == 0 && len(mac) == 32);
    assert(xiao_runtime_hmac_verify(&algorithm, &alias, &message, &mac, &output, 0) == 0);
    assert(output.tag == 1 && output.payload.boolean == 1);
    assert(xiao_runtime_csprng_destroy(&secret, &output, 0) == 0 && output.tag == 0);
    assert(xiao_runtime_csprng_size(&alias, &output, 0) == 6);
    code("X06-RUNTIME-025");
    assert(xiao_runtime_csprng_destroy(&alias, &output, 0) == 0);

    assert(xiao_runtime_aead_new_key(&auto_mode, &key, CRYPTO) == 0 && key.tag == 25);
    assert(xiao_runtime_aead_seal(&key, &message, &empty, &frame, 0) == 0 && len(frame) == 29);
    assert(xiao_runtime_aead_open(&key, &frame, &empty, &output, 0) == 0 && len(output) == 1);
    assert(xiao_runtime_aead_open(&key, &empty, &empty, &output, 0) == 6);
    code("AEAD_AUTH_FAILED");
    assert(len(output) == 1);
    assert(xiao_runtime_aead_destroy(&key, &output, 0) == 0);
    assert(xiao_runtime_aead_new_key(&caller_mode, &caller, CRYPTO) == 0 && caller.tag == 25);
    assert(xiao_runtime_aead_seal_with_nonce(&caller, &nonce, &message, &empty, &frame, 0) == 0);
    assert(xiao_runtime_aead_seal_with_nonce(&caller, &nonce, &message, &empty, &frame, 0) == 6);
    code("AEAD_NONCE_ORDER");
    assert(xiao_runtime_aead_destroy(&caller, &output, 0) == 0);

    assert(xiao_runtime_tls_client(&server, &alpn, &timeout, &tls, CLOCK) == 6);
    code("X06-RUNTIME-026");
    assert(xiao_runtime_tls_client(&server, &alpn, &timeout, &tls, GRANTED) == 0 && tls.tag == 26);
    assert(xiao_runtime_tls_state(&tls, &output, 0) == 0 && output.tag == 8);
    assert(xiao_runtime_tls_remaining_ms(&tls, &output, CLOCK) == 0 && output.payload.integer > 0);
    assert(xiao_runtime_tls_feed(&tls, &empty, &output, GRANTED) == 0 && output.tag == 8);
    assert(xiao_runtime_tls_take_output(&tls, &maximum, &output, CLOCK) == 0 && len(output) > 0);
    assert(xiao_runtime_tls_take_output(&tls, &maximum, &output, CLOCK) == 0 && len(output) == 0);
    assert(xiao_runtime_tls_read(&tls, &maximum, &output, CLOCK) == 6);
    code("TLS_STATE");
    assert(xiao_runtime_tls_write(&tls, &message, &output, CLOCK) == 6);
    code("TLS_STATE");
    assert(xiao_runtime_tls_finish(&tls, &output, CLOCK) == 6);
    code("TLS_STATE");
    assert(xiao_runtime_tls_eof(&tls, &output, CLOCK) == 6);
    code("TLS_FAILED");
    assert(xiao_runtime_tls_destroy(&tls, &output, 0) == 0);
    assert(xiao_runtime_tls_destroy(&tls, &output, 0) == 0);

    Slot *owned[] = {&algorithm, &message, &empty, &nonce, &auto_mode, &caller_mode,
                    &server, &alpn, &output, &secret, &alias, &mac, &key, &caller,
                    &frame, &tls};
    for (size_t index = 0; index < sizeof(owned) / sizeof(owned[0]); ++index) {
        release(owned[index]);
    }
    puts("ABI=1.24 slots=16 tags=24,25,26 entries=22 status=0,1,2,3,6");
    return 0;
}

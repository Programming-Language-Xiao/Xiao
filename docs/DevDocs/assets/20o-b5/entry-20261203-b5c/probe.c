/* 直接链接发布 Runtime 验证 B5C 的值槽与错误状态。 */
#define _CRT_SECURE_NO_WARNINGS
#include <assert.h>
#include <stddef.h>
#include <stdint.h>
#include <stdio.h>
#include <stdlib.h>
#include <string.h>

typedef struct {
    uint32_t tag;
    union { uint64_t raw; int64_t integer; double real; void *handle; } payload;
} XiaoValue;
typedef struct { const uint8_t *ptr; size_t len; } XiaoAbiBytes;
typedef struct { uint8_t *ptr; size_t capacity; } XiaoAbiMutBytes;
typedef struct {
    uint32_t class_tag, kind;
    uint64_t error_id;
    XiaoAbiBytes code, message_id;
    struct { uint64_t start, end; uint8_t present, reserved[7]; } location;
    int32_t exit_code;
    uint32_t stack_depth, param_count;
} XiaoAbiErrorSnapshot;

_Static_assert(sizeof(XiaoValue) == 16 && offsetof(XiaoValue, payload) == 8, "XiaoValue");
_Static_assert(sizeof(XiaoAbiErrorSnapshot) == 88, "XiaoAbiErrorSnapshot");

extern int32_t xiao_runtime_abi_is_compatible(uint32_t, uint32_t);
extern int32_t xiao_runtime_string_new(XiaoAbiBytes, void **);
extern int32_t xiao_runtime_string_copy(void *, XiaoAbiMutBytes, size_t *);
extern XiaoValue xiao_runtime_value_str_owned(void *);
extern XiaoValue xiao_runtime_value_lint_owned(void *);
extern XiaoValue xiao_runtime_value_array_owned(void *);
extern int32_t xiao_runtime_array_new(const XiaoValue *, size_t, void **);
extern int32_t xiao_runtime_value_copy(const XiaoValue *, XiaoValue *);
extern void xiao_runtime_value_release(XiaoValue *);
extern int32_t xiao_runtime_decimal_parse(const XiaoValue *, XiaoValue *);
extern int32_t xiao_runtime_decimal_format(const XiaoValue *, XiaoValue *);
extern int32_t xiao_runtime_fractions_from_decimal(const XiaoValue *, XiaoValue *);
extern int32_t xiao_runtime_fractions_format(const XiaoValue *, XiaoValue *);
extern int32_t xiao_runtime_statistics_mean(const XiaoValue *, XiaoValue *);
extern int32_t xiao_runtime_random_seed_value(const XiaoValue *, XiaoValue *);
extern int32_t xiao_runtime_random_next(const XiaoValue *, XiaoValue *);
extern int32_t xiao_runtime_random_uint64(const XiaoValue *, XiaoValue *);
extern int32_t xiao_runtime_error_snapshot(XiaoAbiErrorSnapshot *);
extern int32_t xiao_runtime_error_exit_code(void);
extern void xiao_runtime_error_clear(void);
extern int32_t xiao_runtime_env_run_native(int32_t (*)(void), uint64_t, int32_t);

static XiaoValue text_value(const char *text, int lint) {
    void *handle = NULL;
    assert(xiao_runtime_string_new((XiaoAbiBytes){(const uint8_t *)text, strlen(text)}, &handle) == 0);
    return lint ? xiao_runtime_value_lint_owned(handle) : xiao_runtime_value_str_owned(handle);
}

static void expect_text(const XiaoValue *value, uint32_t tag, const char *text) {
    uint8_t buffer[64];
    size_t written = 0;
    assert(value->tag == tag);
    assert(xiao_runtime_string_copy(value->payload.handle, (XiaoAbiMutBytes){buffer, sizeof(buffer)}, &written) == 0);
    assert(written == strlen(text) && memcmp(buffer, text, written) == 0);
}

static void expect_pending(uint32_t kind, int32_t process_exit, const char *code) {
    XiaoAbiErrorSnapshot error = {0};
    assert(xiao_runtime_error_snapshot(&error) == 0);
    assert(error.class_tag == kind && xiao_runtime_error_exit_code() == process_exit);
    assert(error.code.len == strlen(code) && memcmp(error.code.ptr, code, error.code.len) == 0);
    xiao_runtime_error_clear();
}

static void release(XiaoValue *value) {
    xiao_runtime_value_release(value);
    assert(value->tag == 0 && value->payload.raw == 0);
}

static int32_t interrupt_inside_entry(void) {
    XiaoValue text = text_value("1.25", 0);
    XiaoValue output = {.tag = 2, .payload.integer = 42};
    const char *marker = getenv("XIAO_INTERNAL_RUN_CANCEL_FILE");
    assert(marker != NULL);
    FILE *file = fopen(marker, "wb");
    assert(file != NULL && fputs("cancel", file) >= 0 && fclose(file) == 0);
    assert(xiao_runtime_decimal_parse(&text, &output) == 8);
    assert(output.tag == 2 && output.payload.integer == 42);
    expect_pending(2, 2, "X09-DRIVER-001");
    release(&text);
    puts("B5C C ABI 8 X09-DRIVER-001，保留输出");
    return 2;
}

int main(int argc, char **argv) {
    if (argc == 2 && strncmp(argv[1], "--__xiao-run-control=", 20) == 0) {
        return xiao_runtime_env_run_native(interrupt_inside_entry, 0, 0);
    }
    assert(xiao_runtime_abi_is_compatible(1, 21) == 1);
    assert(xiao_runtime_abi_is_compatible(1, 22) == 1);
    assert(xiao_runtime_abi_is_compatible(1, 23) == 0);
    XiaoValue text = text_value("0.50", 0), lint = text_value("0", 1);
    XiaoValue decimal = {0}, saved = {0}, fraction = {0}, seed = {0}, next = {0}, out = {0};
    assert(xiao_runtime_decimal_parse(&text, &decimal) == 0 && decimal.tag == 20);
    assert(xiao_runtime_value_copy(&decimal, &saved) == 0);
    release(&decimal);
    assert(xiao_runtime_fractions_from_decimal(&saved, &fraction) == 0 && fraction.tag == 21);
    assert(xiao_runtime_decimal_format(&saved, &out) == 0);
    assert(xiao_runtime_decimal_format(NULL, &out) == 1);
    expect_pending(1, 3, "X06-RUNTIME-012");
    assert(xiao_runtime_decimal_format(&saved, &saved) == 2);
    expect_pending(1, 3, "X06-RUNTIME-012");
    const XiaoValue invalid_handle = {.tag = 20, .payload.handle = NULL};
    assert(xiao_runtime_decimal_format(&invalid_handle, &out) == 3);
    expect_pending(1, 3, "X06-RUNTIME-012");
    assert(xiao_runtime_decimal_format(&fraction, &out) == 6);
    expect_pending(1, 3, "X06-RUNTIME-002");
    expect_text(&out, 8, "0.5");
    assert(xiao_runtime_fractions_format(&fraction, &out) == 0);
    expect_text(&out, 8, "1/2");

    const XiaoValue values[] = {
        {.tag = 5, .payload.real = 1e16},
        {.tag = 5, .payload.real = 1.0},
        {.tag = 5, .payload.real = -1e16},
    };
    void *handle = NULL;
    assert(xiao_runtime_array_new(values, 3, &handle) == 0);
    XiaoValue array = xiao_runtime_value_array_owned(handle);
    assert(xiao_runtime_statistics_mean(&array, &out) == 0 && out.tag == 5);
    assert(out.payload.raw == UINT64_C(0x3fd5555555555555));
    assert(xiao_runtime_random_seed_value(&lint, &seed) == 0 && seed.tag == 22);
    assert(xiao_runtime_random_next(&seed, &next) == 0 && next.tag == 22);
    assert(xiao_runtime_random_uint64(&seed, &out) == 0);
    expect_text(&out, 4, "0");
    assert(xiao_runtime_random_uint64(&next, &out) == 0);
    expect_text(&out, 4, "16294208416658607535");
    XiaoValue *owned[] = {&text, &lint, &saved, &fraction, &seed, &next, &out, &array};
    for (size_t i = 0; i < sizeof(owned) / sizeof(*owned); ++i) release(owned[i]);
    puts("B5C C ABI 1.22，三个标签，状态 0/1/2/3/6，强引用与重试");
    return 0;
}

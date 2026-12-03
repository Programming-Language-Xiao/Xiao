/* 直接链接 B6 发布 Runtime，核对 C 值槽布局、错误和拥有引用。 */
#define _CRT_SECURE_NO_WARNINGS
#include <assert.h>
#include <math.h>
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
extern XiaoValue xiao_runtime_value_array_owned(void *);
extern int32_t xiao_runtime_array_new(const XiaoValue *, size_t, void **);
extern int32_t xiao_runtime_array_get(void *, size_t, XiaoValue *);
extern int32_t xiao_runtime_array_len(void *, size_t *);
extern int32_t xiao_runtime_value_copy(const XiaoValue *, XiaoValue *);
extern void xiao_runtime_value_release(XiaoValue *);
extern int32_t xiao_runtime_regex_compile(const XiaoValue *, XiaoValue *);
extern int32_t xiao_runtime_regex_find(const XiaoValue *, const XiaoValue *, XiaoValue *);
extern int32_t xiao_runtime_regex_is_full_match(const XiaoValue *, const XiaoValue *, XiaoValue *);
extern int32_t xiao_runtime_regex_captures(const XiaoValue *, const XiaoValue *, XiaoValue *);
extern int32_t xiao_runtime_regex_replace_all(const XiaoValue *, const XiaoValue *, const XiaoValue *, XiaoValue *);
extern int32_t xiao_runtime_compression_gzip_compress(const XiaoValue *, const XiaoValue *, XiaoValue *);
extern int32_t xiao_runtime_compression_gzip_decompress(const XiaoValue *, XiaoValue *);
extern int32_t xiao_runtime_compression_zlib_compress(const XiaoValue *, const XiaoValue *, XiaoValue *);
extern int32_t xiao_runtime_compression_zlib_decompress(const XiaoValue *, XiaoValue *);
extern int32_t xiao_runtime_fmt_format_text(const XiaoValue *, const XiaoValue *, XiaoValue *);
extern int32_t xiao_runtime_fmt_format_integer(const XiaoValue *, const XiaoValue *, XiaoValue *);
extern int32_t xiao_runtime_fmt_format_float(const XiaoValue *, const XiaoValue *, XiaoValue *);
extern int32_t xiao_runtime_error_snapshot(XiaoAbiErrorSnapshot *);
extern int32_t xiao_runtime_error_exit_code(void);
extern void xiao_runtime_error_clear(void);
extern int32_t xiao_runtime_env_run_native(int32_t (*)(void), uint64_t, int32_t);

static XiaoValue text_value(const char *text) {
    void *handle = NULL;
    assert(xiao_runtime_string_new((XiaoAbiBytes){(const uint8_t *)text, strlen(text)}, &handle) == 0);
    return xiao_runtime_value_str_owned(handle);
}

static void expect_text(const XiaoValue *value, const char *text) {
    uint8_t buffer[64];
    size_t written = 0;
    assert(value->tag == 8);
    assert(xiao_runtime_string_copy(value->payload.handle, (XiaoAbiMutBytes){buffer, sizeof(buffer)}, &written) == 0);
    assert(written == strlen(text) && memcmp(buffer, text, written) == 0);
}

static void expect_array(const XiaoValue *value, const int64_t *expected, size_t len) {
    size_t count = 0;
    assert(value->tag == 11 && xiao_runtime_array_len(value->payload.handle, &count) == 0);
    assert(count == len);
    for (size_t index = 0; index < count; ++index) {
        XiaoValue item = {0};
        assert(xiao_runtime_array_get(value->payload.handle, index, &item) == 0);
        assert(item.tag == 2 && item.payload.integer == expected[index]);
    }
}

static void expect_pending(uint32_t class_tag, int32_t process_exit, const char *code) {
    XiaoAbiErrorSnapshot error = {0};
    assert(xiao_runtime_error_snapshot(&error) == 0);
    assert(error.class_tag == class_tag && xiao_runtime_error_exit_code() == process_exit);
    assert(error.code.len == strlen(code) && memcmp(error.code.ptr, code, error.code.len) == 0);
    xiao_runtime_error_clear();
}

static void release(XiaoValue *value) {
    xiao_runtime_value_release(value);
    assert(value->tag == 0 && value->payload.raw == 0);
}

static int32_t interrupt_inside_entry(void) {
    XiaoValue text = text_value("a");
    XiaoValue output = {.tag = 2, .payload.integer = 42};
    const char *marker = getenv("XIAO_INTERNAL_RUN_CANCEL_FILE");
    assert(marker != NULL);
    FILE *file = fopen(marker, "wb");
    assert(file != NULL && fputs("cancel", file) >= 0 && fclose(file) == 0);
    assert(xiao_runtime_regex_compile(&text, &output) == 8);
    assert(output.tag == 2 && output.payload.integer == 42);
    expect_pending(2, 2, "X09-DRIVER-001");
    release(&text);
    puts("B6C C ABI status=8 code=X09-DRIVER-001 output=42");
    return 2;
}

int main(int argc, char **argv) {
    if (argc == 2 && strncmp(argv[1], "--__xiao-run-control=", 20) == 0) {
        return xiao_runtime_env_run_native(interrupt_inside_entry, 0, 0);
    }
    assert(xiao_runtime_abi_is_compatible(1, 22) == 1);
    assert(xiao_runtime_abi_is_compatible(1, 23) == 1);
    assert(xiao_runtime_abi_is_compatible(1, 24) == 0);
    XiaoValue pattern = text_value("(a)"), subject = text_value("a");
    XiaoValue replacement = text_value("${1}$$"), plain_template = text_value("{{{}}}");
    XiaoValue int_template = text_value("{:0>6x}"), float_template = text_value("{:.0f}");
    XiaoValue literal_template = text_value("literal");
    XiaoValue program = {0}, saved = {0}, output = {0}, gzip = {0}, zlib = {0};
    assert(xiao_runtime_regex_compile(&pattern, &program) == 0 && program.tag == 23);
    assert(xiao_runtime_value_copy(&program, &saved) == 0);
    release(&program);
    assert(xiao_runtime_regex_find(&saved, &subject, &output) == 0);
    expect_array(&output, (int64_t[]){0, 1}, 2);
    assert(xiao_runtime_regex_captures(&saved, &subject, &output) == 0);
    expect_array(&output, (int64_t[]){0, 1, 0, 1}, 4);
    assert(xiao_runtime_regex_is_full_match(&saved, &subject, &output) == 0);
    assert(output.tag == 1 && output.payload.raw == 1);
    assert(xiao_runtime_regex_replace_all(&saved, &subject, &replacement, &output) == 0);
    expect_text(&output, "a$");
    assert(xiao_runtime_regex_compile(NULL, &output) == 1);
    expect_pending(1, 3, "X06-RUNTIME-012");
    assert(xiao_runtime_regex_compile(&subject, &subject) == 2);
    expect_pending(1, 3, "X06-RUNTIME-012");
    const XiaoValue invalid = {.tag = 23};
    assert(xiao_runtime_regex_find(&invalid, &subject, &output) == 3);
    expect_pending(1, 3, "X06-RUNTIME-012");
    assert(xiao_runtime_regex_compile(&saved, &output) == 6);
    expect_pending(1, 3, "X06-RUNTIME-002");
    expect_text(&output, "a$");

    const XiaoValue bytes[] = {{.tag = 2, .payload.integer = 0}, {.tag = 2, .payload.integer = 255}};
    void *array = NULL;
    assert(xiao_runtime_array_new(bytes, 2, &array) == 0);
    XiaoValue input = xiao_runtime_value_array_owned(array);
    const XiaoValue level = {.tag = 2, .payload.integer = 9};
    assert(xiao_runtime_compression_gzip_compress(&input, &level, &gzip) == 0);
    assert(xiao_runtime_compression_zlib_compress(&input, &level, &zlib) == 0);
    assert(xiao_runtime_compression_gzip_decompress(&gzip, &output) == 0);
    expect_array(&output, (int64_t[]){0, 255}, 2);
    assert(output.payload.handle != input.payload.handle);
    assert(xiao_runtime_compression_zlib_decompress(&zlib, &output) == 0);
    expect_array(&output, (int64_t[]){0, 255}, 2);
    assert(xiao_runtime_compression_gzip_decompress(&input, &output) == 6);
    expect_pending(1, 3, "COMPRESSION_TRUNCATED");
    expect_array(&output, (int64_t[]){0, 255}, 2);

    assert(xiao_runtime_fmt_format_text(&plain_template, &subject, &output) == 0);
    expect_text(&output, "{a}");
    const XiaoValue integer = {.tag = 2, .payload.integer = -31};
    assert(xiao_runtime_fmt_format_integer(&int_template, &integer, &output) == 0);
    expect_text(&output, "000-1f");
    const XiaoValue real = {.tag = 5, .payload.real = -0.25};
    assert(xiao_runtime_fmt_format_float(&float_template, &real, &output) == 0);
    expect_text(&output, "-0");
    const XiaoValue nonfinite = {.tag = 5, .payload.real = INFINITY};
    assert(xiao_runtime_fmt_format_float(&literal_template, &nonfinite, &output) == 6);
    expect_pending(1, 3, "FMT_NONFINITE");
    expect_text(&output, "-0");
    assert(xiao_runtime_fmt_format_text(&plain_template, &subject, &output) == 0);
    expect_text(&output, "{a}");

    XiaoValue *owned[] = {&pattern, &subject, &replacement, &plain_template, &int_template,
        &float_template, &literal_template, &saved, &input, &gzip, &zlib, &output};
    for (size_t index = 0; index < sizeof(owned) / sizeof(*owned); ++index) release(owned[index]);
    puts("B6C C ABI 1.23 tag=23 statuses=0/1/2/3/6 exports=12");
    return 0;
}

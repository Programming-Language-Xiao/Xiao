/* 直接链接 Windows 发布 Runtime 验证 B4C ABI。 */
#define _CRT_SECURE_NO_WARNINGS
#include <assert.h>
#include <stddef.h>
#include <stdint.h>
#include <stdio.h>
#include <stdlib.h>
#include <string.h>

typedef struct {
    uint32_t tag;
    union {
        uint64_t raw;
        int64_t integer;
        uint8_t boolean;
        void *handle;
    } payload;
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

typedef struct {
    XiaoAbiBytes key;
    uint32_t kind;
    int64_t integer;
    XiaoAbiBytes text;
} XiaoAbiErrorParam;

_Static_assert(sizeof(XiaoValue) == 16 && offsetof(XiaoValue, payload) == 8, "XiaoValue layout");
_Static_assert(sizeof(XiaoAbiErrorSnapshot) == 88, "error snapshot layout");
_Static_assert(sizeof(XiaoAbiErrorParam) == 48, "error parameter layout");

extern int32_t xiao_runtime_abi_is_compatible(uint32_t, uint32_t);
extern int32_t xiao_runtime_json_parse_bytes(const uint8_t *, size_t, XiaoValue *);
extern int32_t xiao_runtime_toml_parse_bytes(const uint8_t *, size_t, XiaoValue *);
extern int32_t xiao_runtime_json_array_get(const XiaoValue *, const XiaoValue *, XiaoValue *);
extern int32_t xiao_runtime_json_stringify(const XiaoValue *, XiaoValue *);
extern int32_t xiao_runtime_toml_stringify(const XiaoValue *, XiaoValue *);
extern int32_t xiao_runtime_json_equal(const XiaoValue *, const XiaoValue *, XiaoValue *);
extern void xiao_runtime_value_release(XiaoValue *);
extern int32_t xiao_runtime_value_copy(const XiaoValue *, XiaoValue *);
extern int32_t xiao_runtime_string_copy(void *, XiaoAbiMutBytes, size_t *);
extern int32_t xiao_runtime_error_snapshot(XiaoAbiErrorSnapshot *);
extern int32_t xiao_runtime_error_exit_code(void);
extern int32_t xiao_runtime_error_param(size_t, XiaoAbiErrorParam *);
extern void xiao_runtime_error_clear(void);
extern int32_t xiao_runtime_env_run_native(int32_t (*)(void), uint64_t, int32_t);
extern void xiao_runtime_release_trace_begin(void);
extern void xiao_runtime_release_trace_flush(void);

static int same_bytes(XiaoAbiBytes view, const char *text) {
    return view.len == strlen(text) && memcmp(view.ptr, text, view.len) == 0;
}

static void expect_pending(const char *code, int located) {
    XiaoAbiErrorSnapshot error = {0};
    assert(xiao_runtime_error_snapshot(&error) == 0);
    assert(error.class_tag == 1 && error.exit_code == 3 && same_bytes(error.code, code));
    if (located) {
        int position_parameters = 0;
        for (size_t i = 0; i < error.param_count; ++i) {
            XiaoAbiErrorParam parameter = {0};
            assert(xiao_runtime_error_param(i, &parameter) == 0);
            if (same_bytes(parameter.key, "byte_offset") || same_bytes(parameter.key, "line")) {
                assert(parameter.integer == 1);
                ++position_parameters;
            } else if (same_bytes(parameter.key, "column")) {
                assert(parameter.integer == 2);
                ++position_parameters;
            }
        }
        assert(position_parameters == 3);
    }
    xiao_runtime_error_clear();
}

static void expect_text(const XiaoValue *value, const char *text) {
    uint8_t buffer[256] = {0};
    size_t written = 0;
    assert(value->tag == 8);
    assert(xiao_runtime_string_copy(value->payload.handle, (XiaoAbiMutBytes){buffer, sizeof(buffer)}, &written) == 0);
    assert(same_bytes((XiaoAbiBytes){buffer, written}, text));
}

static void release(XiaoValue *value) {
    xiao_runtime_value_release(value);
    assert(value->tag == 0 && value->payload.raw == 0);
}

static int32_t interrupt_inside_entry(void) {
    const char *marker = getenv("XIAO_INTERNAL_RUN_CANCEL_FILE");
    assert(marker != NULL);
    FILE *file = fopen(marker, "wb");
    assert(file != NULL && fputs("cancel", file) >= 0 && fclose(file) == 0);
    const uint8_t input[] = "x = 1";
    XiaoValue output = {.tag = 2, .payload.integer = 12};
    assert(xiao_runtime_toml_parse_bytes(input, sizeof(input) - 1, &output) == 8);
    assert(output.tag == 2 && output.payload.integer == 12);
    XiaoAbiErrorSnapshot error = {0};
    assert(xiao_runtime_error_snapshot(&error) == 0);
    assert(error.class_tag == 2 && error.exit_code == 4);
    assert(same_bytes(error.code, "X09-DRIVER-001"));
    const int32_t exit_code = xiao_runtime_error_exit_code();
    assert(exit_code == 2);
    xiao_runtime_error_clear();
    puts("B4C TOML checkpoint: 8 X09-DRIVER-001, output unchanged");
    return exit_code;
}

int main(int argc, char **argv) {
    if (argc == 2 && strncmp(argv[1], "--__xiao-run-control=", 20) == 0) {
        return xiao_runtime_env_run_native(interrupt_inside_entry, 0, 0);
    }
    xiao_runtime_release_trace_begin();
    assert(xiao_runtime_abi_is_compatible(1, 20) == 1);
    assert(xiao_runtime_abi_is_compatible(1, 21) == 1);
    assert(xiao_runtime_abi_is_compatible(1, 22) == 0);

    const uint8_t invalid[] = {'[', 0xff, ']'};
    const uint8_t array[] = "[1E+016]";
    const uint8_t toml[] = "x = +1_2.300E+02";
    XiaoValue root = {0}, alias = {0}, child = {0}, text = {0}, table = {0}, equal = {0};
    const XiaoValue first = {.tag = 2, .payload.integer = 0};
    const XiaoValue missing = {.tag = 2, .payload.integer = -1};
    assert(xiao_runtime_json_parse_bytes(array, sizeof(array) - 1, &root) == 0);
    assert(root.tag == 19);
    assert(xiao_runtime_value_copy(&root, &alias) == 0);
    assert(xiao_runtime_json_equal(&root, &alias, &equal) == 0);
    assert(equal.tag == 1 && equal.payload.boolean == 1);
    assert(xiao_runtime_json_array_get(&root, &first, &child) == 0);
    assert(xiao_runtime_json_array_get(&root, &missing, &child) == 5);
    expect_pending("X06-RUNTIME-014", 0);
    assert(xiao_runtime_json_parse_bytes(invalid, sizeof(invalid), &child) == 4);
    expect_pending("DATA_INVALID_UTF8", 1);
    assert(xiao_runtime_toml_parse_bytes(invalid, sizeof(invalid), &child) == 4);
    expect_pending("DATA_INVALID_UTF8", 1);
    assert(xiao_runtime_json_stringify(NULL, &text) == 1);
    expect_pending("X06-RUNTIME-012", 0);
    assert(xiao_runtime_json_stringify(&first, &text) == 6);
    expect_pending("X06-RUNTIME-002", 0);
    assert(xiao_runtime_json_stringify(&child, &child) == 2);
    expect_pending("X06-RUNTIME-012", 0);

    release(&root);
    release(&alias);
    assert(xiao_runtime_json_stringify(&child, &text) == 0);
    expect_text(&text, "1E+016");
    assert(xiao_runtime_toml_parse_bytes(toml, sizeof(toml) - 1, &table) == 0);
    assert(table.tag == 19);
    assert(xiao_runtime_json_stringify(&table, &text) == 0);
    expect_text(&text, "{\"x\":12.300E+02}");
    assert(xiao_runtime_toml_stringify(&table, &text) == 0);
    expect_text(&text, "\"x\" = 12.300E+02\n");

    release(&equal);
    release(&child);
    release(&table);
    release(&text);
    xiao_runtime_release_trace_flush();
    puts("B4C C ABI 1.21: tags, borrow, owned output, 0/1/2/4/5/6, UTF-8, retry");
    return 0;
}

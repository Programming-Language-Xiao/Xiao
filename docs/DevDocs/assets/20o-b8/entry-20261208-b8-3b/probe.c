/* B8 发布库 C ABI 回环探针，输入只来自本地夹具。 */
#define _CRT_SECURE_NO_WARNINGS
#include <assert.h>
#include <stddef.h>
#include <stdint.h>
#include <stdio.h>
#include <stdlib.h>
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
enum { NET = 8, CLOCK = 2, CRYPTO = 256 };
_Static_assert(sizeof(Slot) == 16 && offsetof(Slot, payload) == 8, "slot");
_Static_assert(sizeof(ErrorSnapshot) == 88, "snapshot");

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
extern int32_t xiao_runtime_http_client_open(Slot *, uint64_t);
extern int32_t xiao_runtime_http_request(const Slot *, const Slot *, const Slot *, const Slot *, const Slot *, const Slot *, Slot *, uint64_t);
extern int32_t xiao_runtime_http_request_tls(const Slot *, const Slot *, const Slot *, const Slot *, const Slot *, const Slot *, Slot *, uint64_t);
extern int32_t xiao_runtime_http_client_close(const Slot *, Slot *, uint64_t);
extern int32_t xiao_runtime_http_response_status(const Slot *, Slot *, uint64_t);
extern int32_t xiao_runtime_http_response_headers(const Slot *, Slot *, uint64_t);
extern int32_t xiao_runtime_http_response_body(const Slot *, Slot *, uint64_t);
extern int32_t xiao_runtime_http_response_close(const Slot *, Slot *, uint64_t);
extern int32_t xiao_runtime_http_server_listen(const Slot *, const Slot *, Slot *, uint64_t);
extern int32_t xiao_runtime_http_server_port(const Slot *, Slot *, uint64_t);
extern int32_t xiao_runtime_http_server_next(const Slot *, const Slot *, Slot *, uint64_t);
extern int32_t xiao_runtime_http_request_method(const Slot *, Slot *, uint64_t);
extern int32_t xiao_runtime_http_request_target(const Slot *, Slot *, uint64_t);
extern int32_t xiao_runtime_http_request_path(const Slot *, Slot *, uint64_t);
extern int32_t xiao_runtime_http_request_headers(const Slot *, Slot *, uint64_t);
extern int32_t xiao_runtime_http_request_body(const Slot *, Slot *, uint64_t);
extern int32_t xiao_runtime_http_server_reply(const Slot *, const Slot *, const Slot *, const Slot *, Slot *, uint64_t);
extern int32_t xiao_runtime_http_server_discard(const Slot *, Slot *, uint64_t);
extern int32_t xiao_runtime_http_server_close(const Slot *, Slot *, uint64_t);

static Slot integer(int64_t n) {
    return (Slot){.tag = 2, .payload.integer = n};
}
static Slot string(const char *text) {
    void *handle = NULL;
    assert(xiao_runtime_string_new((Bytes){(const uint8_t *)text, strlen(text)}, &handle) == 0);
    return xiao_runtime_value_str_owned(handle);
}
static Slot array(const Slot *values, size_t n) {
    void *handle = NULL;
    assert(xiao_runtime_array_new(values, n, &handle) == 0);
    return xiao_runtime_value_array_owned(handle);
}
static size_t length(Slot value) {
    size_t n = 0;
    assert(value.tag == 11 && xiao_runtime_array_len(value.payload.handle, &n) == 0);
    return n;
}
static void code(const char *expected) {
    ErrorSnapshot error = {0};
    assert(xiao_runtime_error_snapshot(&error) == 0);
    assert(error.code.len == strlen(expected));
    assert(memcmp(error.code.ptr, expected, error.code.len) == 0);
    if (strncmp(expected, "HTTP_", 5) == 0) {
        assert(error.param_count == 0);
    }
    xiao_runtime_error_clear();
}
static void release(Slot *value) {
    xiao_runtime_value_release_strong(value);
    assert(value->tag == 0);
}
static const char *argument;

static int32_t client_case(void) {
    Slot client = {0}, alias = {0}, response = {0}, output = integer(42), saved = {0};
    Slot method = string("GET"), url = string(argument), empty = array(NULL, 0);
    Slot timeout = integer(3000);
    assert(xiao_runtime_http_client_open(NULL, 0) == 1);
    code("X06-RUNTIME-012");
    assert(xiao_runtime_http_client_open(&client, 0) == 0 && client.tag == 27);
    assert(xiao_runtime_http_client_close(&client, &client, NET) == 2);
    code("X06-RUNTIME-012");
    Slot invalid = {.tag = 27};
    assert(xiao_runtime_http_client_close(&invalid, &output, NET) == 3);
    code("X06-RUNTIME-012");
    assert(xiao_runtime_http_request(&client, &method, &url, &empty, &empty,
                                     &timeout, &output, 0) == 6);
    code("X06-RUNTIME-026");
    assert(output.tag == 2 && output.payload.integer == 42);
    for (uint64_t mask = 0; mask <= (NET | CLOCK); mask += 2) {
        assert(xiao_runtime_http_request_tls(&client, &method, &url, &empty, &empty,
                                             &timeout, &output, mask) == 6);
        code("X06-RUNTIME-026");
    }
    Slot bad_url = string("http://fixture-private@127.0.0.1/");
    assert(xiao_runtime_http_request(&client, &method, &bad_url, &empty, &empty,
                                     &timeout, &output, NET) == 6);
    code("HTTP_INVALID_INPUT");
    assert(output.tag == 2 && output.payload.integer == 42);
    release(&bad_url);
    assert(xiao_runtime_http_request(&client, &method, &url, &empty, &empty,
                                     &timeout, &response, NET) == 0 && response.tag == 28);
    assert(xiao_runtime_http_client_close(&client, &output, NET) == 0);
    assert(xiao_runtime_http_client_close(&client, &output, NET) == 0);
    assert(xiao_runtime_http_response_status(&response, &output, 0) == 0);
    assert(output.tag == 2 && output.payload.integer == 200);
    assert(xiao_runtime_http_response_headers(&response, &output, 0) == 0 && length(output) > 0);
    assert(xiao_runtime_http_response_body(&response, &saved, 0) == 0 && length(saved) == 2);
    assert(xiao_runtime_value_copy(&response, &alias) == 0);
    assert(xiao_runtime_http_response_close(&response, &output, 0) == 0);
    assert(xiao_runtime_http_response_close(&alias, &output, 0) == 0);
    assert(xiao_runtime_http_response_status(&alias, &output, 0) == 6);
    code("X06-RUNTIME-025");
    assert(length(saved) == 2);
    release(&client); release(&response); release(&alias); release(&output);
    release(&saved); release(&method); release(&url); release(&empty);
    puts("HTTP C ABI client passed");
    return 0;
}

static int32_t server_case(void) {
    Slot listener = {0}, request = {0}, alias = {0}, output = integer(42);
    Slot address = string(""), port = integer(0), timeout = integer(3000);
    Slot empty = array(NULL, 0), bytes[] = {integer(111), integer(107)};
    Slot body = array(bytes, 2), status = integer(200);
    assert(xiao_runtime_http_server_listen(&address, &port, &output, 0) == 6);
    code("X06-RUNTIME-026");
    assert(output.payload.integer == 42);
    assert(xiao_runtime_http_server_listen(&address, &port, &listener, NET) == 0);
    assert(listener.tag == 29);
    assert(xiao_runtime_http_server_port(&listener, &output, 0) == 0);
    FILE *ready = fopen(argument, "w");
    assert(ready != NULL);
    fprintf(ready, "%lld", (long long)output.payload.integer);
    fclose(ready);
    assert(xiao_runtime_http_server_next(&listener, &timeout, &request, NET) == 0);
    assert(request.tag == 30 && xiao_runtime_value_copy(&request, &alias) == 0);
    assert(xiao_runtime_http_request_method(&request, &output, 0) == 0 && output.tag == 8);
    assert(xiao_runtime_http_request_target(&request, &output, 0) == 0 && output.tag == 8);
    assert(xiao_runtime_http_request_path(&request, &output, 0) == 0 && output.tag == 8);
    assert(xiao_runtime_http_request_headers(&request, &output, 0) == 0 && length(output) > 0);
    assert(xiao_runtime_http_request_body(&request, &output, 0) == 0 && length(output) == 0);
    assert(xiao_runtime_http_server_reply(&request, &(Slot){.tag = 2, .payload.integer = 99}, &empty, &body, &output, NET) == 6);
    code("HTTP_INVALID_INPUT");
    assert(xiao_runtime_http_server_reply(&request, &status, &empty, &body, &output, NET) == 0);
    assert(xiao_runtime_http_server_discard(&alias, &output, NET) == 0);
    assert(xiao_runtime_http_server_discard(&request, &output, NET) == 0);
    assert(xiao_runtime_http_server_close(&listener, &output, NET) == 0);
    assert(xiao_runtime_http_server_close(&listener, &output, NET) == 0);
    release(&listener); release(&request); release(&alias); release(&output);
    release(&address); release(&empty); release(&body);
    puts("HTTP C ABI server passed");
    return 0;
}

static int32_t no_grant(void) {
    Slot client = {0}, output = integer(42);
    assert(xiao_runtime_http_client_open(&client, 0) == 0);
    assert(xiao_runtime_http_client_close(&client, &output, NET) == 6);
    code("X06-RUNTIME-026");
    assert(output.tag == 2 && output.payload.integer == 42);
    release(&client); release(&output);
    return 0;
}

static int32_t interrupt(void) {
    Slot server = {0}, output = integer(42), address = string("");
    const Slot port = integer(0);
    assert(xiao_runtime_http_server_listen(&address, &port, &server, NET) == 0);
    const char *marker = getenv("XIAO_INTERNAL_RUN_CANCEL_FILE");
    assert(marker != NULL);
    FILE *file = fopen(marker, "wb");
    assert(file != NULL && fputs("cancel", file) >= 0 && fclose(file) == 0);
    assert(xiao_runtime_http_server_close(&server, &output, NET) == 8);
    assert(output.tag == 2 && output.payload.integer == 42);
    assert(xiao_runtime_error_exit_code() == 2);
    code("X09-DRIVER-001");
    assert(xiao_runtime_http_server_port(&server, &output, 0) == 8);
    code("X09-DRIVER-001");
    release(&server); release(&address); release(&output);
    puts("HTTP C ABI status=8 exit=2");
    return 2;
}

int main(int argc, char **argv) {
    assert(xiao_runtime_abi_is_compatible(1, 25));
    assert(argc >= 2);
    if (argc == 2 && strncmp(argv[1], "--__xiao-run-control=", 20) == 0) {
        return xiao_runtime_env_run_native(interrupt, NET, 0);
    }
    if (strcmp(argv[1], "denied") == 0) {
        return xiao_runtime_env_run_native(no_grant, 0, 0);
    }
    assert(argc == 3);
    argument = argv[2];
    return xiao_runtime_env_run_native(
        strcmp(argv[1], "client") == 0 ? client_case : server_case, NET, 0);
}

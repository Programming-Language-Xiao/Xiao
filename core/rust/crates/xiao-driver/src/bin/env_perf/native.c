/* B3-4E 示例进程。通过现有嵌入入口为每次负载创建新环境。 */
#include "worker.h"

typedef struct {
    uint32_t tag;
    uint64_t payload;
} XiaoValue;

extern int32_t xiao_application_main(void);
extern int32_t xiao_runtime_env_run_injected(int32_t (*entry)(void), const uint8_t *data,
                                            size_t len, uint64_t capabilities);

static uint64_t operation_ns;
static int observed;
static int measure_snapshot;
static double snapshot_start;
static double snapshot_seconds;

/* 语言程序只输出一个 Int，值为实测纳秒或黄金验证失败的 -1。 */
int32_t xiao_b3_measure_print(const XiaoValue *values, size_t length, uint64_t capabilities) {
    if (observed || !values || length != 1 || capabilities != XIAO_B3_MASK
        || values[0].tag != 2 || values[0].payload > INT64_MAX) {
        fail("unexpected Xiao output or env validation failed");
    }
    observed = 1;
    operation_ns = values[0].payload;
    return 0;
}

static int32_t run_language(void) {
    if (measure_snapshot) snapshot_seconds = clock_seconds() - snapshot_start;
    return xiao_application_main();
}

int main(int argc, char **argv) {
    if (argc != 2) fail("expected one workload argument");
    measure_snapshot = strcmp(argv[1], "snapshot") == 0;
#if defined(_WIN32)
    unsigned long pid = (unsigned long)GetCurrentProcessId();
#else
    unsigned long pid = (unsigned long)getpid();
#endif
    printf("{\"event\":\"baseline\",\"pid\":%lu,\"memory\":", pid);
    memory_json(stdout);
    puts("}");
    fflush(stdout);

    FILE *file = fopen("snapshot.json", "rb");
    if (!file || fseek(file, 0, SEEK_END) != 0) fail("cannot open snapshot");
    long length = ftell(file);
    if (length <= 0 || fseek(file, 0, SEEK_SET) != 0) fail("invalid snapshot length");
    uint8_t *data = malloc((size_t)length);
    if (!data || fread(data, 1, (size_t)length, file) != (size_t)length) fail("cannot read snapshot");
    fclose(file);

    unsigned repeats;
    while (scanf("%u", &repeats) == 1 && repeats != 0) {
        double seconds = 0;
        for (unsigned i = 0; i < repeats; ++i) {
            observed = 0;
            if (measure_snapshot) snapshot_start = clock_seconds();
            int32_t status = xiao_runtime_env_run_injected(run_language, data, (size_t)length,
                                                          XIAO_B3_MASK);
            if (status != 0) {
                free(data);
                return status;
            }
            if (!observed) fail("the workload did not report its validation");
            seconds += measure_snapshot ? snapshot_seconds : (double)operation_ns / 1e9;
        }
        printf("{\"event\":\"sample\",\"repeats\":%u,\"seconds\":%.12f,\"memory\":", repeats, seconds);
        memory_json(stdout);
        puts("}");
        fflush(stdout);
    }
    free(data);
    return 0;
}

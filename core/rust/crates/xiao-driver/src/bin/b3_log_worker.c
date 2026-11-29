/* 采样进程反复进入同一生成入口，每次由发布 Runtime 建立新的运行视图。 */
#include "worker.h"

extern int32_t xiao_b3_log_run_once(void);

int main(void) {
#if defined(_WIN32)
    unsigned long pid = (unsigned long)GetCurrentProcessId();
#else
    unsigned long pid = (unsigned long)getpid();
#endif
    fprintf(stderr, "{\"event\":\"baseline\",\"pid\":%lu,\"memory\":", pid);
    memory_json(stderr);
    fputs("}\n", stderr);
    fflush(stderr);

    unsigned repeats;
    while (scanf("%u", &repeats) == 1 && repeats != 0) {
        double start = clock_seconds();
        for (unsigned i = 0; i < repeats; ++i) {
            int32_t status = xiao_b3_log_run_once();
            if (status != 0) return status;
        }
        double seconds = clock_seconds() - start;
        fprintf(stderr, "{\"event\":\"sample\",\"repeats\":%u,\"seconds\":%.12f,\"memory\":",
                repeats, seconds);
        memory_json(stderr);
        fputs("}\n", stderr);
        fflush(stderr);
    }
    return 0;
}

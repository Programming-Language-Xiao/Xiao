/* C 批采样入口：先等待校准命令，再反复调用产品生成的 main。 */
#include "env_perf/worker.h"
extern int main(void);

static void sample(void) {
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
            int status = main();
            if (status != 0) exit(status);
        }
        if (fflush(stdout) != 0) fail("stdout flush failed");
        double seconds = clock_seconds() - start;
        fprintf(stderr, "{\"event\":\"sample\",\"repeats\":%u,\"seconds\":%.12f,\"memory\":", repeats, seconds);
        memory_json(stderr);
        fputs("}\n", stderr);
        fflush(stderr);
    }
    exit(0);
}

#if defined(_WIN32)
#pragma section(".CRT$XCU", read)
__declspec(allocate(".CRT$XCU")) void (*b3_sampler_slot)(void) = sample;
#pragma comment(linker, "/include:b3_sampler_slot")
#else
__attribute__((constructor)) static void b3_sampler_initialize(void) {
    sample();
}
#endif

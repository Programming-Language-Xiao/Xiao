#ifndef XIAO_PERFORMANCE_WORKER_H
#define XIAO_PERFORMANCE_WORKER_H

#if defined(__APPLE__)
#define _DARWIN_C_SOURCE 1
#elif !defined(_WIN32)
#define _POSIX_C_SOURCE 200809L
#endif
#include <stdint.h>
#include <stdio.h>
#include <stdlib.h>
#include <string.h>
#if defined(_WIN32)
#include <windows.h>
#include <psapi.h>
#else
#include <time.h>
#include <unistd.h>
#if defined(__APPLE__)
#include <mach/mach.h>
#include <sys/resource.h>
#endif
#endif

static void fail(const char *message) {
    fprintf(stderr, "%s\n", message);
    exit(1);
}

static double clock_seconds(void) {
#if defined(_WIN32)
    LARGE_INTEGER frequency, ticks;
    if (!QueryPerformanceFrequency(&frequency) || !QueryPerformanceCounter(&ticks)) {
        fail("QueryPerformanceCounter failed");
    }
    return (double)ticks.QuadPart / (double)frequency.QuadPart;
#else
    struct timespec ticks;
    if (clock_gettime(CLOCK_MONOTONIC, &ticks) != 0) fail("clock_gettime failed");
    return (double)ticks.tv_sec + (double)ticks.tv_nsec / 1e9;
#endif
}

static void memory_json(FILE *stream) {
    uint64_t current = 0, peak = 0;
#if defined(_WIN32)
    const char *method = "working-set/peak-working-set", *unit = "bytes";
    const uint64_t factor = 1;
    PROCESS_MEMORY_COUNTERS counters;
    if (GetProcessMemoryInfo(GetCurrentProcess(), &counters, sizeof(counters))) {
        current = (uint64_t)counters.WorkingSetSize;
        peak = (uint64_t)counters.PeakWorkingSetSize;
    }
#elif defined(__APPLE__)
    const char *method = "resident-size/getrusage-ru-maxrss", *unit = "bytes";
    const uint64_t factor = 1;
    struct mach_task_basic_info info;
    mach_msg_type_number_t count = MACH_TASK_BASIC_INFO_COUNT;
    struct rusage usage;
    if (task_info(mach_task_self(), MACH_TASK_BASIC_INFO, (task_info_t)&info, &count) == KERN_SUCCESS
        && getrusage(RUSAGE_SELF, &usage) == 0 && usage.ru_maxrss >= 0) {
        current = (uint64_t)info.resident_size;
        peak = (uint64_t)usage.ru_maxrss;
    }
#else
    const char *method = "proc-vmrss-vmhwm", *unit = "KiB";
    const uint64_t factor = 1024;
    FILE *status = fopen("/proc/self/status", "r");
    if (status) {
        char line[256];
        unsigned long long rss = 0, hwm = 0;
        while (fgets(line, sizeof(line), status)) {
            if (sscanf(line, "VmRSS: %llu kB", &rss) == 1) continue;
            (void)sscanf(line, "VmHWM: %llu kB", &hwm);
        }
        fclose(status);
        current = (uint64_t)rss;
        peak = (uint64_t)hwm;
    }
#endif
    if (current == 0 || peak < current) {
        fputs("null", stream);
        return;
    }
    fprintf(stream, "{\"method\":\"%s\",\"unit\":\"%s\",\"current_raw\":%llu,\"peak_raw\":%llu,"
           "\"current_bytes\":%llu,\"peak_bytes\":%llu}", method, unit,
           (unsigned long long)current, (unsigned long long)peak,
           (unsigned long long)(current * factor), (unsigned long long)(peak * factor));
}

#endif

"""Measure the isolated Rust identity fixture using Windows kernel peak working set."""
import argparse
import ctypes
from ctypes import wintypes
import hashlib
import json
from pathlib import Path
import subprocess
import time

parser = argparse.ArgumentParser()
parser.add_argument("--test-binary", required=True)
parser.add_argument("--output", required=True)
args = parser.parse_args()

class Counters(ctypes.Structure):
    _fields_ = [("cb", wintypes.DWORD), ("PageFaultCount", wintypes.DWORD)] + [
        (name, ctypes.c_size_t) for name in ("PeakWorkingSetSize", "WorkingSetSize",
        "QuotaPeakPagedPoolUsage", "QuotaPagedPoolUsage", "QuotaPeakNonPagedPoolUsage",
        "QuotaNonPagedPoolUsage", "PagefileUsage", "PeakPagefileUsage")]

query = ctypes.WinDLL("psapi").GetProcessMemoryInfo
query.argtypes = [wintypes.HANDLE, ctypes.POINTER(Counters), wintypes.DWORD]
query.restype = wintypes.BOOL
rows = []
for index in range(3):
    command = [args.test_binary, "obfuscation::link_text::tests::identity_memory_fixture",
               "--exact", "--ignored", "--nocapture"]
    start = time.perf_counter()
    with Path(args.output).with_suffix(f".{index}.log").open("wb") as log:
        process = subprocess.Popen(command, stdout=log, stderr=subprocess.STDOUT)
        sampled_rss = 0
        peak = 0
        while True:
            c = Counters()
            c.cb = ctypes.sizeof(c)
            if not query(int(process._handle), ctypes.byref(c), c.cb):
                raise ctypes.WinError()
            sampled_rss = max(sampled_rss, c.WorkingSetSize)
            peak = max(peak, c.PeakWorkingSetSize)
            if process.poll() is not None:
                break
            time.sleep(0.01)
        assert process.returncode == 0
    rows.append({"iteration": index, "exit": process.returncode,
                 "wall_seconds": time.perf_counter() - start,
                 "kernel_peak_working_set_bytes": peak, "sampled_max_rss_bytes": sampled_rss})
result = {"scope": "isolated identity fixture, not whole compiler/process tree",
          "method": "GetProcessMemoryInfo PeakWorkingSetSize; 10ms polling; three independent processes",
          "test_binary_sha256": hashlib.sha256(Path(args.test_binary).read_bytes()).hexdigest(),
          "text_depth": 24, "text_bytes_each": 1048576, "native_bytes": 33554432,
          "formal_threshold_approved": False, "rows": rows}
Path(args.output).write_text(json.dumps(result, indent=2) + "\n", encoding="utf-8")
print(json.dumps(result, indent=2))

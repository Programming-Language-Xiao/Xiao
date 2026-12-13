"""以只读方式重跑 B8 HTTP 精确 Rust 测试并保存脱敏输出。"""

from __future__ import annotations

import subprocess
from datetime import datetime, timezone
from pathlib import Path


ROOT = Path(__file__).resolve().parents[6]
LOGS = Path(__file__).resolve().parents[1] / "logs"
CASES = {
    "client": "http::client::tests::b8_1_http_client",
    "server": "http::server::tests::b8_2_http_server",
}


def main() -> int:
    LOGS.mkdir(parents=True, exist_ok=True)
    results = []
    for name, test in CASES.items():
        command = [
            "cargo",
            "test",
            "-p",
            "xiao-runtime-http",
            test,
            "--",
            "--exact",
            "--nocapture",
        ]
        completed = subprocess.run(
            command,
            cwd=ROOT / "core" / "rust",
            text=True,
            stdout=subprocess.PIPE,
            stderr=subprocess.STDOUT,
            check=False,
        )
        log_path = LOGS / f"{name}-exact.log"
        log_path.write_text(completed.stdout, encoding="utf-8")
        results.append(
            {
                "case": name,
                "test": test,
                "exit_code": completed.returncode,
                "log": str(log_path.relative_to(ROOT)).replace("\\", "/"),
            }
        )
    stamp = datetime.now(timezone.utc).isoformat()
    summary = [f"UTC {stamp}", "probe=existing exact Rust HTTP unit tests"]
    summary.extend(
        f"{item['case']} exit={item['exit_code']} log={item['log']}"
        for item in results
    )
    (LOGS / "probe-summary.txt").write_text("\n".join(summary) + "\n", encoding="utf-8")
    return 0 if all(item["exit_code"] == 0 for item in results) else 1


if __name__ == "__main__":
    raise SystemExit(main())

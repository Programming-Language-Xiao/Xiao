#!/usr/bin/env python3
"""清理探针临时工作目录中的大源码/IR/EXE，保留仓库证据与固定候选材料。

只删除 --work 指定的隔离临时目录（必须在非仓库临时位置）；生成器参数、摘要、
大小、SHA 与日志已写入证据目录。默认不触碰 core/runtime/SDK/manifest/plugin。
"""

import argparse
import hashlib
import json
import pathlib
import shutil


def file_sha(path):
    digest = hashlib.sha256()
    with pathlib.Path(path).open("rb") as stream:
        while True:
            chunk = stream.read(1024 * 1024)
            if not chunk:
                break
            digest.update(chunk)
    return digest.hexdigest()


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--work", required=True)
    parser.add_argument("--out", required=True)
    parser.add_argument("--preserve-root", action="store_true")
    args = parser.parse_args()
    work = pathlib.Path(args.work).resolve()
    repo = pathlib.Path(__file__).resolve().parents[6].resolve()
    if work.exists():
        if work == repo or repo in work.parents:
            raise SystemExit(f"refusing to clean repository path: {work}")
        if len(work.parts) < 3:
            raise SystemExit(f"refusing to clean overly broad path: {work}")
    records = []
    total = 0
    if work.exists():
        for path in sorted(work.rglob("*")):
            if path.is_file() and not path.is_symlink():
                size = path.stat().st_size
                records.append(
                    {
                        "path": str(path),
                        "bytes": size,
                        "sha256": file_sha(path),
                    }
                )
                total += size
    result = {
        "scope": "isolated probe work directory only; evidence dir, fixed candidates and SDK/Runtime/manifest/plugin preserved",
        "work": str(work),
        "removed_files": len(records),
        "bytes_removed": total,
        "records": records,
    }
    out = pathlib.Path(args.out)
    out.parent.mkdir(parents=True, exist_ok=True)
    out.write_text(json.dumps(result, indent=2, ensure_ascii=False) + "\n", encoding="utf-8")
    if work.exists():
        shutil.rmtree(work)
    print(f"removed {len(records)} files, {total} bytes from {work}")


if __name__ == "__main__":
    main()

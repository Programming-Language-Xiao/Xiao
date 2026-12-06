from hashlib import sha256
import json
from pathlib import Path
import re
import subprocess
import sys
from zipfile import ZIP_DEFLATED, ZipFile

products, baseline, task, logs = map(Path, sys.argv[1:])
rows = json.loads(baseline.read_bytes())["windows"]
task.mkdir()
results = []
def path_arg(value):
    if isinstance(value, str):
        return value
    return b"".join(word.to_bytes(2, "little") for word in value["Windows"]).decode("utf-16-le")

for row in rows:
    name = f'{row["case"]}/{row["runtime_mode"]}-o{row["optimization"]}'
    product = products / name
    exe = product / "carrier.exe"
    for path, digest in [
        (exe, row["binary"]), (product / "carrier.ll", row["llvm"]),
        (product / "carrier.exe.map", row["map"]["sha256"]),
    ]:
        assert sha256(path.read_bytes()).hexdigest() == digest, path
    assert row["verification"] == "complete" and row["declared"] == row["observed"] and not row["unclassified"]
    for phase, expected_exit in row["exits"].items():
        work = task / name / phase
        (work / "demo").mkdir(parents=True)
        original = json.loads((product / f"{phase}.json").read_bytes())
        argv = [str(exe)] + [path_arg(arg) for arg in original["argv"]]
        environment = {path_arg(key): path_arg(value) for key, value in original["environment"] if value is not None}
        with (work / "stdout").open("xb") as stdout_file, (work / "stderr").open("xb") as stderr_file:
            result = subprocess.run(argv, cwd=work, env=environment, stdout=stdout_file, stderr=stderr_file, timeout=20)
        stdout = (work / "stdout").read_bytes()
        stderr = (work / "stderr").read_bytes()
        summary = {"case": name, "phase": phase, "argv": argv, "cwd": str(work), "environment": environment, "exit": result.returncode,
                   "binary_sha256": row["binary"], "linked_map_sha256": row["map"]["sha256"]}
        (work / "run.json").write_text(json.dumps(summary, ensure_ascii=False, indent=2), encoding="utf-8")
        results.append(summary)
        assert result.returncode == expected_exit, (name, stderr)
        assert stderr == (product / f"{phase}.stderr").read_bytes(), (name, stderr)
        expected = (product / f"{phase}.stdout").read_bytes()
        if row["case"].startswith("args-"):
            line_end = expected.index(b"\n")
            expected = f"program={exe}".encode("utf-8") + expected[line_end:]
        if row["case"] == "mixed" and row["runtime_mode"] == "release":
            stamp = rb"\d{4}-\d\d-\d\dT\d\d:\d\d:\d\d\.\d{3}Z"
            assert len(re.findall(stamp, stdout)) == 2
            assert re.sub(stamp, b"", stdout) == re.sub(stamp, b"", expected)
        else:
            assert stdout == expected, (name, phase, stdout, expected)
        assert not list((work / "demo").iterdir())
assert len(results) == 30 and sum(result["exit"] == 0 for result in results) == 28
output = logs / "c-native-replay.zip"
with ZipFile(output, "x", ZIP_DEFLATED) as archive:
    for item in sorted(task.rglob("*")):
        if item.is_file():
            archive.write(item, item.relative_to(task).as_posix())
with ZipFile(output) as archive:
    assert archive.testzip() is None and len(archive.namelist()) == 90
print(f"28 份原生正例、2 份未捕获错误完成封存执行回归。SHA-256 {sha256(output.read_bytes()).hexdigest()}")

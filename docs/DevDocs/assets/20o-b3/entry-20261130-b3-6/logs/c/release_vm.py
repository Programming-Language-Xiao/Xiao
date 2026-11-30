"""用普通 release 核心复跑本期两条导入和六模块混合样本。"""

import argparse
import json
from pathlib import Path
import re

from compare_versions import Evidence, run_request, stdout, validate_live


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("core", type=Path)
    parser.add_argument("fixtures", type=Path)
    parser.add_argument("output", type=Path)
    parser.add_argument("triple")
    args = parser.parse_args()
    target = {
        "triple": args.triple, "pointer_width": 64, "endian": "little",
        "object_format": "coff" if args.triple.endswith("msvc") else "elf",
    }
    evidence = Evidence(args.output.resolve())
    source = evidence.cwd / "main.xiao"
    for fixture in sorted(path for path in args.fixtures.iterdir() if (path / "source.txt").is_file()):
        options = json.loads((fixture / "input.json").read_bytes())["options"]
        expected = (fixture / "golden.stdout").read_text(encoding="utf-8")
        source.write_bytes((fixture / "source.txt").read_bytes())
        request = {
            "type": "run", "language_version": "0.1.0", "runtime_version": "0.1.0",
            "target": target, "optimization": {"level": 0, "debug": False},
            "source": {"module": "main", "path": str(source), "text": source.read_text(encoding="utf-8")},
            "options": options,
        }
        cases = [("source", request)]
        source.unlink()
        cases.extend((ext, run_request(fixture / f"main.{ext}", options)) for ext in ("xiaoc", "xar"))
        for operation, request in cases:
            if operation == "source":
                source.write_bytes((fixture / "source.txt").read_bytes())
            response = evidence.protocol(f"{fixture.name}-{operation}", args.core, 28, request)
            output = stdout(response)
            if operation == "source":
                source.unlink()
            if fixture.name == "mixed":
                validate_live(output, expected)
            elif fixture.name.startswith("log-"):
                stamp = r"\d{4}-\d\d-\d\dT\d\d:\d\d:\d\d\.\d{3}Z"
                assert len(re.findall(stamp, output)) == 2
                assert re.sub(stamp, "", output) == re.sub(stamp, "", expected)
            else:
                assert output == expected, (fixture.name, operation, output)
            assert not any((evidence.cwd / "demo").iterdir())
    assert len(evidence.rows) == 39


if __name__ == "__main__":
    main()

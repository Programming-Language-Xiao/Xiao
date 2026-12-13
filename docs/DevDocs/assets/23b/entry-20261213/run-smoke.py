"""23B-1 actual host regression. Large artifacts and raw requests stay outside the repo."""
import argparse, copy, hashlib, json, pathlib, struct, subprocess, time


def sha(path):
    return hashlib.sha256(pathlib.Path(path).read_bytes()).hexdigest()


def frame(value):
    data = json.dumps(value).encode()
    return struct.pack(">Q", len(data)) + data


def call(core, request):
    hello = dict(type="hello", request_id="hello", protocol_version=1, core_version=1)
    result = subprocess.run([str(pathlib.Path(core).resolve())], input=frame(hello)+frame(request), capture_output=True, timeout=300)
    data = result.stdout
    responses = []
    while data:
        assert len(data) >= 8
        size = struct.unpack(">Q", data[:8])[0]
        responses.append(json.loads(data[8:8+size]))
        data = data[8+size:]
    assert responses and not result.stderr
    response = responses[-1]
    assert result.returncode == 0 or response.get("error", {}).get("code") == "X11-CLI-OBF-001"
    if request.get("obfuscation") is not None:
        public = json.dumps(response)
        for secret in [request["output"], request["toolchain"]["clang"], request["obfuscation"]["seed"] if len(request["obfuscation"]["seed"])>5 else "NEVER_PRINT_THIS_SENTINEL"]:
            assert secret not in public, "public response leak"
    return response


def main():
    parser = argparse.ArgumentParser()
    for key in ["core", "fixtures", "work", "summary"]:
        parser.add_argument("--"+key, required=True)
    parser.add_argument("--expect-coverage-rejection", action="store_true")
    parser.add_argument("--injections-only", action="store_true")
    args = parser.parse_args()
    work = pathlib.Path(args.work).resolve()
    work.mkdir(parents=True, exist_ok=True)
    fixtures = json.loads(pathlib.Path(args.fixtures).read_text(encoding="utf-8"))
    records = json.loads(pathlib.Path(args.summary).read_text(encoding="utf-8"))["records"] if args.injections_only else []
    if args.injections_only:
        for name in ["control", "denied", "error"]:
            result = subprocess.run([str(work/(name+"-baseline.exe"))],capture_output=True,timeout=30)
            assert result.returncode == (0 if name == "control" else 3)
            assert result.stdout == (b"0\n0\n1\n1\n" if name == "control" else b"")
            assert (not result.stderr) if name == "control" else ((b"X06-RUNTIME-026" if name == "denied" else b"X06-RUNTIME-013") in result.stderr)
            assert (work/(name+"-all.exe")).read_bytes() == b"previous EXE sentinel"
            assert not (work/(name+"-all.exe.ll")).exists() and not (work/".xiao-cache").exists()
            for row in records:
                if row["case"] == name+"-all.exe":
                    row.update(old_preserved=True,no_new_ir=True,no_success_cache=True,baseline_golden_equal=True)
        records = [row for row in records if row["case"].endswith(".exe")]
    def build(name, fixture, config, output=None):
        request = copy.deepcopy(fixture["request"])
        request["output"] = str(output or work/name)
        request["llvm_ir_output"] = None if config is None else str(work/(name+".ll"))
        request["optimization"]["level"] = 0
        request["optimization"]["debug"] = False
        if config is not None:
            request["obfuscation"] = config
            if args.expect_coverage_rejection:
                pathlib.Path(request["output"]).write_bytes(b"previous EXE sentinel")
        start = time.monotonic()
        response = call(args.core, request)
        code = response.get("error", {}).get("code")
        row = {"case":name,"exit":response.get("exit_code"),"code":code,"elapsed_seconds":time.monotonic()-start}
        records.append(row)
        pathlib.Path(args.summary).write_text(json.dumps({"core_sha256":sha(args.core),"records":records},indent=2)+"\n",encoding="utf-8")
        return request,response,row
    config = dict(schema_version=1,passes=["sub","bcf","fla"],seed="1")
    for fixture in ([] if args.injections_only else fixtures[:3]):
        name = fixture["request"]["request_id"]
        baseline, br, _ = build(name+"-baseline.exe",fixture,None)
        assert br.get("exit_code")==0, br
        expected = subprocess.run([baseline["output"]],capture_output=True,timeout=30)
        golden_exit = 0 if name == "control" else 3
        golden_stdout = b"0\n0\n1\n1\n" if name == "control" else b""
        assert expected.returncode == golden_exit and expected.stdout == golden_stdout
        if name == "control":
            assert not expected.stderr
        else:
            assert (b"X06-RUNTIME-026" if name == "denied" else b"X06-RUNTIME-013") in expected.stderr
        golden = True
        request,response,row = build(name+"-all.exe",fixture,config)
        if args.expect_coverage_rejection:
            assert row["code"] in ["X11-CLI-OBF-007","X11-CLI-OBF-008"],response
            assert pathlib.Path(request["output"]).read_bytes()==b"previous EXE sentinel"
            assert not pathlib.Path(request["llvm_ir_output"]).exists()
            assert not (work/".xiao-cache").exists()
            row.update(old_preserved=True,no_new_ir=True,no_success_cache=True,baseline_golden_equal=golden)
            continue
        assert response.get("exit_code")==0, response
        actual = subprocess.run([request["output"]],capture_output=True,timeout=30)
        assert (actual.returncode,actual.stdout,actual.stderr)==(expected.returncode,expected.stdout,expected.stderr)
        row["golden_equal"] = True
        row["exe_sha256"] = sha(request["output"])
    fixture=fixtures[0]
    if not args.expect_coverage_rejection:
        request, response, row = build("repeat.exe",fixture,config)
        assert response.get("exit_code")==0,response
        row["same_seed_binary_equal"] = sha(request["output"])==records[1]["exe_sha256"]
        assert row["same_seed_binary_equal"]
        request, response, row = build("seed-max.exe",fixture,{**config,"seed":"18446744073709551615"})
        assert response.get("exit_code")==0,response
        row["different_seed_binary_differs"] = sha(request["output"])!=records[1]["exe_sha256"]
        assert row["different_seed_binary_differs"]
    old=work/"preserved.exe";old.write_bytes(b"previous EXE sentinel")
    for label,patch in [("seed-zero",{"obfuscation":{**config,"seed":"0"}}),("unknown-pass",{"obfuscation":{**config,"passes":["unknown"]}}),("null-config",{"obfuscation":None}),("non-native",{"type":"run"})]:
        invalid=copy.deepcopy(fixture["request"]);invalid.update(patch);invalid.setdefault("obfuscation",config);invalid["output"]=str(old);invalid["llvm_ir_output"]=str(work/"should-not-exist.ll")
        response=call(args.core,invalid)
        assert response.get("exit_code")!=0 and response["error"]["code"]=="X11-CLI-OBF-001",response
        assert old.read_bytes()==b"previous EXE sentinel" and not pathlib.Path(invalid["llvm_ir_output"]).exists()
        records.append({"case":label,"code":response["error"]["code"],"old_preserved":True})
    invalid=copy.deepcopy(fixture["request"]);invalid["obfuscation"]=config;invalid["toolchain"]["obfuscation_opt"]=str(work/"missing-opt");invalid["output"]=str(old);invalid["llvm_ir_output"]=None
    response=call(args.core,invalid)
    assert response["error"]["code"]=="X11-CLI-OBF-002",response
    assert old.read_bytes()==b"previous EXE sentinel"
    records.append({"case":"missing-opt","code":response["error"]["code"],"old_preserved":True})
    invalid["toolchain"]["obfuscation_opt"] = str(pathlib.Path(args.core).resolve())
    response=call(args.core,invalid)
    assert response["error"]["code"]=="X11-CLI-OBF-003",response
    assert old.read_bytes()==b"previous EXE sentinel"
    records.append({"case":"wrong-opt-content","code":response["error"]["code"],"old_preserved":True})
    pathlib.Path(args.summary).write_text(json.dumps({"core_sha256":sha(args.core),"records":records,"scope":"coverage-rejection" if args.expect_coverage_rejection else "semantic-differential","failures":[]},indent=2)+"\n",encoding="utf-8")


if __name__ == "__main__":
    main()

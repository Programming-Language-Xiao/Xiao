"""Actual xiao build CLI probe, isolated from repo/global config. Never substitute protocol calls."""
import argparse,hashlib,importlib.util,json,os,pathlib,shutil,subprocess

def sha(path):return hashlib.sha256(pathlib.Path(path).read_bytes()).hexdigest()
def embedded(path):
    data=pathlib.Path(path).read_bytes();magic=b"XIAO-OBF-V1\0";assert data.count(magic)==1
    at=data.index(magic)+len(magic);length=int.from_bytes(data[at:at+8],"little");payload=data[at+8:at+8+length]
    assert data[at+8+length:at+8+length+64]==hashlib.sha256(payload).hexdigest().encode()
    value=json.loads(payload);assert value["domain"]=="xiao.obfuscation.v1";return value

def main():
    p=argparse.ArgumentParser()
    for key in ["core","runtime","sdk","manifest","work","summary"]:p.add_argument("--"+key,required=True)
    p.add_argument("--quick",action="store_true")
    a=p.parse_args();repo=pathlib.Path(__file__).resolve().parents[5];work=pathlib.Path(a.work).resolve();work.mkdir(parents=True,exist_ok=True)
    assert not any(parent.joinpath("config.xiao").exists() for parent in [work,*work.parents]),"probe requires config-free ancestors"
    manifest=json.loads(pathlib.Path(a.manifest).read_text());plugin=pathlib.Path(next(f["path"] for f in manifest["files"] if f["role"]=="plugin"));env=os.environ.copy()
    env.update(XIAO_CORE_PATH=str(pathlib.Path(a.core).resolve()),XIAO_RUNTIME_LIBRARY=str(pathlib.Path(a.runtime).resolve()),XIAO_CLANG=str(pathlib.Path(a.sdk)/("bin/clang.exe" if os.name=="nt" else "bin/clang")),XIAO_LLVM_AS=str(pathlib.Path(a.sdk)/("bin/llvm-as.exe" if os.name=="nt" else "bin/llvm-as")),XIAO_LLC=str(pathlib.Path(a.sdk)/("bin/llc.exe" if os.name=="nt" else "bin/llc")),XIAO_OPT=next(f["path"] for f in manifest["files"] if f["role"]=="opt"),XIAO_HOME=str(work/"home"),NO_COLOR="1")
    cli=[shutil.which("bun"),str(repo/"cli/ts/src/main.ts")];assert cli[0]
    sources={"control":"def choose(bool flag) -> int\n    if flag\n        return 1\n    return 0\n\nvalue = 0\nwhile value < 4\n    print(choose(value > 1))\n    value = value + 1\n",
        "denied":'from std.env import get\nget("XIAO_23B_PROBE")\n',"error":"value = 0\nprint(10 // value)\n"}
    for name,text in sources.items():(work/(name+".xiao")).write_text(text)
    rows=[];goldens={};successful=[]
    def save(complete=False):pathlib.Path(a.summary).write_text(json.dumps(dict(scope="actual-xiao-build-cli",core_sha256=sha(a.core),runtime_sha256=sha(a.runtime),records=rows,complete=complete),indent=2)+"\n")
    def build(name,level,passes,seed="1",label=None,expect=None,auxiliary_rejection=False):
        label=label or f"{name}-O{level}-{'-'.join(passes) or 'plain'}"
        output=work/(label+".exe");ir=work/(label+".ll");old=b"previous EXE sentinel";output.write_bytes(old)
        cmd=cli+["build",str(work/(name+".xiao")),"-o",str(output),f"-O{level}","--json"]+["-"+s for s in passes]
        if passes:cmd += ["--obf-seed",seed]
        if auxiliary_rejection:
            assert passes and expect==["X11-CLI-OBF-009"]
            cmd += ["--emit-llvm",str(ir)]
        cache=work/".xiao-cache/xiao.obfuscation.v1"
        cache_before=set(cache.iterdir()) if cache.exists() else set()
        result=subprocess.run(cmd,cwd=work,env=env,capture_output=True,timeout=360)
        parsed=json.loads(result.stdout);row=dict(case=label,level=level,passes=passes,exit=result.returncode,code=parsed.get("error",{}).get("code",parsed.get("code")),stage=parsed.get("error",{}).get("phase"));rows.append(row);save()
        if result.returncode:
            assert row["code"] in (expect or ["X11-CLI-OBF-007","X11-CLI-OBF-008"]),parsed
            if auxiliary_rejection:
                assert result.returncode==64,parsed
                row["check"]="R1-auxiliary-output-rejected"
            assert output.read_bytes()==old and not ir.exists()
            assert (set(cache.iterdir()) if cache.exists() else set())==cache_before
            row.update(old_preserved=True,no_new_ir=True,no_new_success_cache=True)
        else:
            assert expect is None,parsed
            run=subprocess.run([str(output)],capture_output=True,timeout=30);observed=(run.returncode,run.stdout,run.stderr)
            if not passes:
                assert run.returncode==(0 if name=="control" else 3)
                assert run.stdout==(b"0\n0\n1\n1\n" if name=="control" else b"")
                assert (not run.stderr) if name=="control" else ((b"X06-RUNTIME-026" if name=="denied" else b"X06-RUNTIME-013") in run.stderr)
                goldens[(name,level)]=observed
            else:
                assert observed==goldens[(name,level)],label
                value=embedded(output);assert value["config"]["passes"]==passes and value["config"]["seed"]==seed
                public=json.loads(parsed["value"]["value"]);row.update(semantic_equal=True,exe_sha256=sha(output),identity_readback=True,cache_hit=public["cache_hit"])
                successful.append((name,level,passes,row))
            row.update(stdout_hex=run.stdout.hex(),stderr_hex=run.stderr.hex(),runtime_exit=run.returncode)
        save();return row
    # Run before the success matrix, including --quick, so a later R2 failure
    # cannot hide whether the explicit R1 contract was checked.
    build("control",0,["sub"],label="r1-emit-llvm-sub",expect=["X11-CLI-OBF-009"],auxiliary_rejection=True)
    build("control",0,["sub","bcf","fla"],label="r1-emit-llvm-all",expect=["X11-CLI-OBF-009"],auxiliary_rejection=True)
    for name in sources:
        for level in ([0] if a.quick else range(4)):
            build(name,level,[])
            for mask in ([4] if a.quick else range(1,8)):
                build(name,level,[s for i,s in enumerate(["sub","bcf","fla"]) if mask&(1<<i)])
    for name in sources:assert any(item[0]==name for item in successful),"no actual successful obfuscation for "+name
    name,level,passes,first=next(item for item in successful if item[0]=="control" and item[2]==["fla"])
    repeat=build(name,level,passes,label="seed-repeat");assert repeat["exe_sha256"]==first["exe_sha256"] and repeat["cache_hit"]
    for seed in ["2","18446744073709551615"]:
        row=build(name,level,passes,seed,label="seed-"+seed);assert row["exit"]==0 and not row["cache_hit"] and row["exe_sha256"]!=first["exe_sha256"]
    source=work/"control.xiao";source.write_text(sources["control"]+"\n")
    assert not build("control",0,["fla"],label="source-change")["cache_hit"];source.write_text(sources["control"])
    assert build("control",0,["fla"],label="source-restored")["cache_hit"]
    backup=plugin.with_name(plugin.name+".probe-backup");assert not backup.exists();original=sha(plugin)
    try:
        plugin.rename(backup);build("control",0,["fla"],label="missing-plugin",expect=["X11-CLI-OBF-002"])
        plugin.write_bytes(b"invalid plugin ABI/architecture");build("control",0,["fla"],label="bad-plugin",expect=["X11-CLI-OBF-003"])
    finally:
        if backup.exists():
            if plugin.exists():plugin.unlink()
            backup.rename(plugin)
        assert sha(plugin)==original
    source.write_text("value = 1\n");build("control",0,["fla"],label="zero-effective",expect=["X11-CLI-OBF-008"]);source.write_text(sources["control"])
    # 128× growth policy: control O0 bcf+fla is now an admissible success and
    # must reuse the matrix build; over-128 rejection is covered by unit tests.
    bcf_fla_repeat=build("control",0,["bcf","fla"],label="bcf-fla-repeat")
    if not a.quick:
        assert bcf_fla_repeat["cache_hit"]
    save(True)

if __name__=="__main__":main()

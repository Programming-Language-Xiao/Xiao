"""Real product build matrix. Rejections remain explicit; no pass/seed/limit fallback."""
import argparse,copy,hashlib,json,pathlib,subprocess,time
import importlib.util
spec=importlib.util.spec_from_file_location("smoke",pathlib.Path(__file__).with_name("run-smoke.py"))
smoke=importlib.util.module_from_spec(spec);spec.loader.exec_module(smoke)

def sha(path):return hashlib.sha256(pathlib.Path(path).read_bytes()).hexdigest()
def identity(path):
    data=pathlib.Path(path).read_bytes();magic=b"XIAO-OBF-V1\0";at=data.index(magic)+len(magic)
    size=int.from_bytes(data[at:at+8],"little");return json.loads(data[at+8:at+8+size])

def main():
    p=argparse.ArgumentParser()
    for key in ["core","fixtures","work","summary"]:p.add_argument("--"+key,required=True)
    p.add_argument("--quick",action="store_true")
    p.add_argument("--matrix-only",action="store_true")
    p.add_argument("--all-samples",action="store_true")
    a=p.parse_args();work=pathlib.Path(a.work).resolve();work.mkdir(parents=True,exist_ok=True)
    fixtures=json.loads(pathlib.Path(a.fixtures).read_text(encoding="utf-8"));records=[];baselines={}
    def save():pathlib.Path(a.summary).write_text(json.dumps(dict(core_sha256=sha(a.core),records=records,scope="actual-product-candidate",complete=False),indent=2)+"\n")
    def build(fixture,level,passes,seed="1",label=None):
        name=fixture["request"]["request_id"];label=label or f"{name}-O{level}-{'-'.join(passes) or 'plain'}-{seed}"
        r=copy.deepcopy(fixture["request"]);r["optimization"]["level"]=level;r["optimization"]["debug"]=False
        r["output"]=str(work/(label+".exe"));r["llvm_ir_output"]=str(work/(label+".ll")) if passes else None
        if passes:r["obfuscation"]=dict(schema_version=1,passes=passes,seed=seed);pathlib.Path(r["output"]).write_bytes(b"old EXE sentinel")
        start=time.monotonic();response=smoke.call(a.core,r)
        row=dict(case=label,level=level,passes=passes,exit=response.get("exit_code"),code=response.get("error",{}).get("code"),stage=response.get("error",{}).get("phase"),elapsed_seconds=time.monotonic()-start)
        records.append(row);save()
        if row["exit"]==0:
            result=subprocess.run([r["output"]],capture_output=True,timeout=30)
            observed=(result.returncode,result.stdout,result.stderr)
            if not passes:baselines[(name,level)]=observed
            else:
                assert observed==baselines[(name,level)],(label,"semantic mismatch")
                row["semantic_equal"]=True;row["exe_sha256"]=sha(r["output"])
                row["cache_hit"]=json.loads(response["value"]["value"]).get("cache_hit")
                data=identity(r["output"]);row["identity_sha256"]=hashlib.sha256(json.dumps(data,sort_keys=True).encode()).hexdigest();row["coverage"]=data["report"]
        else:
            assert passes and row["code"] in [f"X11-CLI-OBF-{n:03}" for n in range(1,11)],response
            assert pathlib.Path(r["output"]).read_bytes()==b"old EXE sentinel"
            assert not pathlib.Path(r["llvm_ir_output"]).exists()
            row["old_preserved"]=True
        save();return row,r
    for fixture in (fixtures[:1] if a.matrix_only and not a.all_samples else fixtures[:3]):
        levels=[0] if a.quick or (fixture!=fixtures[0] and not a.all_samples) else range(4)
        for level in levels:
            build(fixture,level,[])
            masks=[4] if a.quick or (fixture!=fixtures[0] and not a.all_samples) else range(1,8)
            for mask in masks:
                build(fixture,level,[p for i,p in enumerate(["sub","bcf","fla"]) if mask&(1<<i)])
    good=next((r for r in records if r.get("semantic_equal")),None)
    if good and not a.matrix_only:
        fixture=next(f for f in fixtures if good["case"].startswith(f["request"]["request_id"]+"-"))
        repeat,_=build(fixture,good["level"],good["passes"],label="same-seed-repeat")
        repeat["same_seed_binary_equal"]=repeat.get("exe_sha256")==good["exe_sha256"]
        assert repeat["same_seed_binary_equal"]
        for seed in ["2","18446744073709551615"]:
            row,_=build(fixture,good["level"],good["passes"],seed,label="different-seed-"+seed)
            if row["exit"]==0:row["different_seed_binary"]=row["exe_sha256"]!=good["exe_sha256"]
    save()
    data=json.loads(pathlib.Path(a.summary).read_text());data["complete"]=True
    data["successes"]=sum(r["exit"]==0 and bool(r["passes"]) for r in records)
    data["rejections"]=sum(r["exit"]!=0 for r in records)
    pathlib.Path(a.summary).write_text(json.dumps(data,indent=2)+"\n")

if __name__=="__main__":main()

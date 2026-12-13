"""Compare original and observation-only plugin output; save counted reports, never seeds in logs."""
import argparse, hashlib, itertools, json, pathlib, subprocess

def main():
    p=argparse.ArgumentParser()
    for key in ["opt","old","new","input","work","summary"]: p.add_argument("--"+key,required=True)
    a=p.parse_args(); work=pathlib.Path(a.work).resolve();work.mkdir(parents=True,exist_ok=True)
    records=[]
    for level in range(4):
        optimized=work/f"O{level}.ll"
        subprocess.run([a.opt,f"-passes=default<O{level}>","-S",a.input,"-o",str(optimized)],check=True,capture_output=True)
        for mask in range(1,8):
            names=[s for i,s in enumerate(["substitution(loop=1)","bcf(prob=100,loop=1)","flattening(minBlocks=2)"]) if mask&(1<<i)]
            results=[]
            for kind,plugin in [("old",a.old),("new",a.new)]:
                output=work/f"O{level}-{mask}-{kind}.ll";report=work/f"O{level}-{mask}-{kind}.json"
                cmd=[a.opt,"-load-pass-plugin="+plugin,"-passes=obfuscation,verify","-obf-all="+",".join(names),"-obf-seed=1","-obf-deterministic","-obf-verify","-obf-report-json="+str(report),"-S",str(optimized),"-o",str(output)]
                r=subprocess.run(cmd,capture_output=True,timeout=300)
                assert r.returncode==0, (level,mask,kind,r.returncode)
                results.append(output.read_bytes())
            assert results[0]==results[1],(level,mask,"observation changed IR")
            data=json.loads(report.read_text())
            counts=[dict(function=f["name"],passes=[{k:v for k,v in q.items() if k in ["id","eligible","eligible_sites","transformations","actual_changed","status","skip_reason","observation_reason","budget_limited"]} for q in f["passes"]]) for f in data["functions"]]
            records.append(dict(level=level,mask=mask,ir_identical=True,ir_sha256=hashlib.sha256(results[1]).hexdigest(),counts=counts))
            pathlib.Path(a.summary).write_text(json.dumps(dict(records=records,failures=[]),indent=2)+"\n")

if __name__=="__main__":main()

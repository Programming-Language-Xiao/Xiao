"""Exercise actual product cache admission and reject changed untrusted tool inputs."""
import argparse,copy,hashlib,importlib.util,json,pathlib,subprocess
s=importlib.util.spec_from_file_location("smoke",pathlib.Path(__file__).with_name("run-smoke.py"));smoke=importlib.util.module_from_spec(s);s.loader.exec_module(smoke)
def main():
    p=argparse.ArgumentParser()
    for key in ["core","fixtures","work","summary"]:p.add_argument("--"+key,required=True)
    a=p.parse_args();work=pathlib.Path(a.work).resolve();work.mkdir(parents=True,exist_ok=True);base=json.loads(pathlib.Path(a.fixtures).read_text(encoding="utf-8"))[0]["request"];records=[]
    def call(label,expected_hit,change=None):
        r=copy.deepcopy(base);r["output"]=str(work/(label+".exe"));r["llvm_ir_output"]=None;r["optimization"]["debug"]=False;r["optimization"]["level"]=0;r["obfuscation"]=dict(schema_version=1,passes=["fla"],seed="1")
        if change:change(r)
        response=smoke.call(a.core,r);assert response.get("exit_code")==0,response
        value=json.loads(response["value"]["value"]);assert value["cache_hit"]==expected_hit,(label,value)
        result=subprocess.run([r["output"]],capture_output=True,timeout=30);assert (result.returncode,result.stdout,result.stderr)==(0,b"0\n0\n1\n1\n",b"")
        records.append(dict(case=label,cache_hit=value["cache_hit"],identity_sha256=value["identity_sha256"],exe_sha256=hashlib.sha256(pathlib.Path(r["output"]).read_bytes()).hexdigest(),golden_equal=True))
        pathlib.Path(a.summary).write_text(json.dumps(dict(records=records,complete=False),indent=2)+"\n")
    call("initial",False);call("exact-repeat",True)
    assert records[0]["exe_sha256"]==records[1]["exe_sha256"]
    call("seed-change",False,lambda r:r["obfuscation"].update(seed="2"))
    call("source-change",False,lambda r:r["source"].update(text=r["source"]["text"]+"\n"))
    call("optimization-change",False,lambda r:r["optimization"].update(level=1))
    call("pass-change",False,lambda r:r["obfuscation"].update(passes=["bcf"]))
    call("source-path-only",True,lambda r:r["source"].update(path=str(work/"same-content.xiao")))
    assert len({r["identity_sha256"] for r in records[:6]})==5
    pathlib.Path(a.summary).write_text(json.dumps(dict(records=records,complete=True,limitations="tool/plugin/source-patch manifest changes require a rebuilt pinned core; mismatches are preflight rejection, not accepted cache reuse"),indent=2)+"\n")
if __name__=="__main__":main()

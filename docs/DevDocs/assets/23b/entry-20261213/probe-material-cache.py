"""Actual builds after benign archive/link-input content changes; no Runtime source/ABI edits."""
import argparse,copy,hashlib,importlib.util,json,os,pathlib,shutil,subprocess
s=importlib.util.spec_from_file_location("smoke",pathlib.Path(__file__).with_name("run-smoke.py"));smoke=importlib.util.module_from_spec(s);s.loader.exec_module(smoke)
def main():
    p=argparse.ArgumentParser()
    for key in ["core","fixtures","sdk","work","summary"]:p.add_argument("--"+key,required=True)
    a=p.parse_args();work=pathlib.Path(a.work).resolve();work.mkdir(parents=True,exist_ok=True)
    base=json.loads(pathlib.Path(a.fixtures).read_text(encoding="utf-8"))[0]["request"];sdk=pathlib.Path(a.sdk);suffix=".exe" if os.name=="nt" else ""
    source=work/"unused.c";source.write_text("int xiao_23b_unused_probe_symbol(void) { return 0; }\n")
    obj=work/"unused.o";subprocess.run([str(sdk/"bin"/("clang"+suffix)),"-target",base["target"]["triple"],"-c",str(source),"-o",str(obj)],check=True,capture_output=True)
    runtime=work/pathlib.Path(base["toolchain"]["runtime_library"]).name;shutil.copyfile(base["toolchain"]["runtime_library"],runtime)
    subprocess.run([str(sdk/"bin"/("llvm-ar"+suffix)),"r",str(runtime),str(obj)],check=True,capture_output=True)
    original=hashlib.sha256(pathlib.Path(base["toolchain"]["runtime_library"]).read_bytes()).hexdigest();changed=hashlib.sha256(runtime.read_bytes()).hexdigest();assert original!=changed
    rows=[]
    def build(label,hit,alter=None):
        r=copy.deepcopy(base);r["optimization"]["debug"]=False;r["obfuscation"]={"schema_version":1,"passes":["fla"],"seed":"1"};r["output"]=str(work/(label+".exe"));r["llvm_ir_output"]=None
        if alter:alter(r)
        response=smoke.call(a.core,r);assert response.get("exit_code")==0,response
        public=json.loads(response["value"]["value"]);assert public["cache_hit"]==hit,(label,public)
        result=subprocess.run([r["output"]],capture_output=True,timeout=30);assert (result.returncode,result.stdout,result.stderr)==(0,b"0\n0\n1\n1\n",b"")
        rows.append(dict(case=label,cache_hit=hit,identity=public["identity_sha256"],golden_equal=True))
        pathlib.Path(a.summary).write_text(json.dumps(dict(records=rows,complete=False),indent=2)+"\n")
    build("initial",False)
    if not base["toolchain"]["native_static_libraries"]:
        data=(work/"initial.exe").read_bytes();at=data.index(b"XIAO-OBF-V1\0")+len(b"XIAO-OBF-V1\0");length=int.from_bytes(data[at:at+8],"little")
        identity=json.loads(data[at+8:at+8+length])
        base["toolchain"]["native_static_libraries"]=[v["argument"] for v in identity["runtime_link_inputs"]["native"]]
    build("same-inputs",True)
    build("runtime-content-change",False,lambda r:r["toolchain"].update(runtime_library=str(runtime)))
    build("runtime-restored",True)
    build("link-input-added",False,lambda r:r["toolchain"]["native_static_libraries"].append(str(obj)))
    build("link-input-restored",True)
    pathlib.Path(a.summary).write_text(json.dumps(dict(records=rows,complete=True,original_runtime_sha256=original,changed_archive_sha256=changed,unused_object_sha256=hashlib.sha256(obj.read_bytes()).hexdigest(),runtime_source_or_abi_changed=False),indent=2)+"\n")
if __name__=="__main__":main()

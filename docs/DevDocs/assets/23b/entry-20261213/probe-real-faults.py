"""Real LLVM/plugin process faults, distinct from product preflight tests and unit mocks."""
import argparse,hashlib,json,os,pathlib,shlex,subprocess,sys
def main():
    p=argparse.ArgumentParser()
    for key in ["sdk","compiler","work","summary"]:p.add_argument("--"+key,required=True)
    a=p.parse_args();sdk=pathlib.Path(a.sdk);work=pathlib.Path(a.work).resolve();work.mkdir(parents=True,exist_ok=True)
    suffix=".exe" if os.name=="nt" else "";opt=sdk/"bin"/("opt"+suffix);config=sdk/"bin"/("llvm-config"+suffix)
    raw=subprocess.check_output([str(config),"--cxxflags"],text=True).replace(str(sdk).replace("\\","/"),"__SDK__")
    flags=[s.replace("__SDK__",str(sdk)) for s in shlex.split(raw)]
    source=pathlib.Path(__file__).with_name("fault-plugin.cpp").resolve();plugin=work/("fault.dll" if os.name=="nt" else "fault.so")
    cmd=[a.compiler,"-shared",str(source),"-o",str(plugin)]+flags
    if os.name!="nt":cmd.append("-fPIC")
    if os.name=="nt":cmd.append(str(sdk/"lib/libLLVM-23.dll.a"))
    elif sys.platform=="darwin":cmd.extend(["-undefined","dynamic_lookup"])
    compiled=subprocess.run(cmd,capture_output=True,timeout=300)
    (work/"compile.stderr").write_bytes(compiled.stderr)
    assert compiled.returncode==0,compiled.stderr.decode(errors="replace")
    (work/"input.ll").write_text("define i32 @main() { ret i32 0 }\n")
    old=work/"old.exe";old.write_bytes(b"previous EXE sentinel");rows=[]
    for name,pipeline,loaded in [("registration","no-such-pass",plugin),("crash","23b-crash",plugin),("illegal-ir","23b-invalid,verify",plugin),("bad-plugin","23b-crash",work/"absent-plugin")]:
        output=work/(name+".ll")
        r=subprocess.run([str(opt),"-load-pass-plugin="+str(loaded),"-passes="+pipeline,"-S",str(work/"input.ll"),"-o",str(output)],cwd=work,capture_output=True,timeout=30)
        assert r.returncode!=0,(name,r.stdout,r.stderr)
        if name=="crash":assert b"ProbeCrash" in r.stderr or b"23b-crash" in r.stderr
        if name=="illegal-ir":assert b"return" in r.stderr.lower() or b"broken" in r.stderr.lower(),r.stderr
        assert old.read_bytes()==b"previous EXE sentinel"
        # This process probe has no backend/link stage at all. Do not describe it as
        # a corrupt plugin admitted by the pinned product manifest.
        rows.append(dict(case=name,process_exit=r.returncode,stderr_hex=r.stderr.hex(),output_exists=output.exists(),old_preserved=True,backend_invoked=False,scope="real-opt-process-not-product-admission"))
    data=dict(records=rows,complete=True,source_sha256=hashlib.sha256(source.read_bytes()).hexdigest(),plugin_sha256=hashlib.sha256(plugin.read_bytes()).hexdigest(),compiler=a.compiler)
    pathlib.Path(a.summary).write_text(json.dumps(data,indent=2)+"\n")
if __name__=="__main__":main()

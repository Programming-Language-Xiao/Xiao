"""Serial product preflight/publication failures; restore the approved plugin in finally."""
import argparse,copy,ctypes,hashlib,importlib.util,json,os,pathlib,shutil,subprocess
s=importlib.util.spec_from_file_location("smoke",pathlib.Path(__file__).with_name("run-smoke.py"));smoke=importlib.util.module_from_spec(s);s.loader.exec_module(smoke)

def main():
    p=argparse.ArgumentParser()
    for key in ["core","fixtures","manifest","work","summary"]:p.add_argument("--"+key,required=True)
    a=p.parse_args();work=pathlib.Path(a.work).resolve();work.mkdir(parents=True,exist_ok=True)
    manifest=json.loads(pathlib.Path(a.manifest).read_text());plugin=pathlib.Path(next(f["path"] for f in manifest["files"] if f["role"]=="plugin"))
    original_sha=hashlib.sha256(plugin.read_bytes()).hexdigest();backup=plugin.with_name(plugin.name+".23b-injection-backup")
    assert not backup.exists()
    base=json.loads(pathlib.Path(a.fixtures).read_text(encoding="utf-8"))[0]["request"];records=[]
    def call(label,code,patch=None):
        r=copy.deepcopy(base);r["obfuscation"]=dict(schema_version=1,passes=["fla"],seed="1");r["optimization"]["debug"]=False;r["optimization"]["level"]=0
        out=work/(label+".exe")
        if not out.exists():out.write_bytes(b"old EXE sentinel")
        r["output"]=str(out);r["llvm_ir_output"]=str(work/(label+".ll"))
        if patch:patch(r)
        result=smoke.call(a.core,r);assert result.get("error",{}).get("code")==code,result
        assert out.read_bytes()==b"old EXE sentinel" and not pathlib.Path(r["llvm_ir_output"]).exists()
        assert not (work/".xiao-cache").exists()
        records.append(dict(case=label,code=code,stage=result["error"].get("phase"),old_preserved=True,no_new_ir=True,no_success_cache=True))
        pathlib.Path(a.summary).write_text(json.dumps(dict(records=records,complete=False),indent=2)+"\n")
    try:
        plugin.rename(backup)
        call("missing-plugin","X11-CLI-OBF-002")
        # Deliberately foreign format on Linux; a system DLL without the plugin ABI on Windows.
        foreign=pathlib.Path("C:/Windows/SysWOW64/kernel32.dll") if os.name=="nt" else pathlib.Path("/bin/true")
        shutil.copyfile(foreign,plugin)
        call("wrong-plugin-identity-or-abi","X11-CLI-OBF-003")
    finally:
        if backup.exists():
            if plugin.exists():plugin.unlink()
            backup.rename(plugin)
        assert hashlib.sha256(plugin.read_bytes()).hexdigest()==original_sha
    call("zero-effective","X11-CLI-OBF-008",lambda r:r["source"].update(text="value = 1\n"))
    if os.name=="nt":
        out=work/"publish-locked.exe";out.write_bytes(b"old EXE sentinel")
        kernel=ctypes.WinDLL("kernel32",use_last_error=True);kernel.CreateFileW.restype=ctypes.c_void_p
        handle=kernel.CreateFileW(str(out),0x80000000,1,None,3,0,None)
        assert handle not in [None,ctypes.c_void_p(-1).value]
        def lock_patch(r):r["output"]=str(out)
        try:call("publish-locked","X11-CLI-OBF-010",lock_patch)
        finally:
            kernel.CloseHandle.argtypes=[ctypes.c_void_p];kernel.CloseHandle(handle)
    pathlib.Path(a.summary).write_text(json.dumps(dict(records=records,complete=True,plugin_restored=True,original_plugin_sha256=original_sha),indent=2)+"\n")

if __name__=="__main__":main()

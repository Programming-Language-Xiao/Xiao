"""Prepare only the frozen bottle/source; write an explicit CI-local pinned manifest before Rust builds."""
import hashlib,json,os,pathlib,platform,shutil,subprocess,sys,urllib.request

def sha(path):return hashlib.sha256(pathlib.Path(path).read_bytes()).hexdigest()
def run(*args):return subprocess.check_output(args,text=True).strip()
def main():
    assert platform.system()=="Darwin" and platform.machine()=="arm64"
    repo=pathlib.Path(os.environ["GITHUB_WORKSPACE"]);work=pathlib.Path(os.environ["OBF_WORK"]);receipt=pathlib.Path(os.environ["OBF_RECEIPT"])
    work.mkdir(parents=True,exist_ok=True);receipt.mkdir(parents=True,exist_ok=True)
    recipe=repo/"docs/DevDocs/assets/23b/entry-20261213";old=repo/"docs/DevDocs/assets/23a-ollvm/entry-20261213-fix2"
    sdk=pathlib.Path("/opt/homebrew/Cellar/llvm/23.1.7_1")
    baseline=json.loads((recipe/"manifest-history/macos-before-fix3.json").read_text())
    observer=json.loads((repo/"core/rust/crates/xiao-codegen-llvm/src/obfuscation/macos.json").read_text())
    assert observer["manifest_variant"]=="23b-observer-v1" and observer["parameters_version"]==1
    bottle=json.loads((old/"macos/brew-llvm.json").read_text())["formulae"][0]["bottle"]["stable"]["files"]["arm64_sequoia"]
    assert bottle["sha256"]=="c93fada41d7af629c53e6db771d2f64e77ff1a8c9b1b19fdb59bab5003c329a8"
    token=json.load(urllib.request.urlopen("https://ghcr.io/token?service=ghcr.io&scope=repository:homebrew/core/llvm:pull"))["token"]
    request=urllib.request.Request(bottle["url"],headers={"Authorization":"Bearer "+token})
    archive=work/"llvm-fixed.tar.gz"
    with urllib.request.urlopen(request) as response,archive.open("wb") as output:shutil.copyfileobj(response,output)
    assert sha(archive)==bottle["sha256"],"fixed bottle digest mismatch"
    # This is a disposable CI runner. Preserve its existing installation as
    # evidence, then materialize the exact verified bottle at its fixed install
    # name so dyld cannot silently use the old libLLVM from the runner.
    if sdk.exists():shutil.move(str(sdk),str(work/"runner-preexisting-llvm"))
    subprocess.run(["tar","-xzf",str(archive),"-C","/opt/homebrew/Cellar"],check=True)
    opt_link=pathlib.Path("/opt/homebrew/opt/llvm")
    if opt_link.exists():assert opt_link.resolve()==sdk.resolve(),"llvm opt link drift"
    else:opt_link.symlink_to(sdk,target_is_directory=True)
    # Derive exact file identities from the authenticated-by-digest bottle, never
    # from the runner's relocatable Homebrew llvm-config executable.
    manifest=observer.copy();manifest["files"]=[]
    for entry in baseline["files"]:
        if entry["role"]=="plugin":continue
        relative=pathlib.Path(entry["path"]).relative_to("/opt/homebrew/Cellar/llvm/23.1.7_1")
        path=sdk/relative;assert path.is_file(),str(relative)
        manifest["files"].append(dict(role=entry["role"],path=str(path),sha256=sha(path)))
    # Freeze the verified bottle-derived bytes before executing build tools.
    (receipt/"observer-tools-before-build.json").write_text(json.dumps(manifest,indent=2)+"\n")
    assert run(str(sdk/"bin/llvm-config"),"--version")=="23.1.7"
    source=work/"fixed-source"
    subprocess.run(["git","init",str(source)],check=True)
    subprocess.run(["git","-C",str(source),"config","core.autocrlf","false"],check=True)
    subprocess.run(["git","-C",str(source),"config","core.eol","lf"],check=True)
    subprocess.run(["git","-C",str(source),"fetch","--depth=1","https://github.com/und3ath/xollvm.git","fd20aaf2f8a14097b16552c0f8d7422cbe6105f1"],check=True)
    subprocess.run(["git","-C",str(source),"checkout","--detach","FETCH_HEAD"],check=True)
    subprocess.run([sys.executable,str(recipe/"prepare-observer.py"),"--source",str(source),"--destination",str(work/"observed-source"),"--receipt",str(receipt),"--cmake-patch",str(old/"xollvm-cmake.patch")],check=True)
    expected=json.loads((recipe/"source-identity.json").read_text());actual=json.loads((receipt/"source-identity.json").read_text())
    assert actual==expected,"observation patch/source drift"
    assert observer["source_manifest_sha256"]==actual["manifest_sha256"]
    assert observer["applied_content_tree_sha256"]==actual["applied_content_tree_sha256"]
    assert observer["patches"]==[baseline["patches"][0],actual["observation_patch_sha256"]]
    assert sha(recipe/"xollvm-observation.patch")==sha(receipt/"xollvm-observation.patch")
    build=work/"plugin-build"
    cmd=["cmake","-S",str(work/"observed-source"),"-B",str(build),"-G","Ninja","-DLLVM_DIR="+str(sdk/"lib/cmake/llvm"),"-DCMAKE_C_COMPILER="+str(sdk/"bin/clang"),"-DCMAKE_CXX_COMPILER="+str(sdk/"bin/clang++"),"-D_AES_CLANG_EXE="+str(sdk/"bin/clang"),"-DOBF_ENABLE_RDTSC_STRETCH=OFF","-DCMAKE_BUILD_TYPE=Release"]
    if run(str(sdk/"bin/llvm-config"),"--has-rtti")=="NO":cmd.append("-DCMAKE_CXX_FLAGS=-fno-rtti")
    subprocess.run(cmd,check=True);subprocess.run(["cmake","--build",str(build),"-j","2"],check=True)
    plugin=next(p for p in [build/"Obfuscator.dylib",build/"Obfuscator.so"] if p.is_file())
    manifest["files"].append(dict(role="plugin",path=str(plugin),sha256=sha(plugin)))
    linker=sdk/"bin/ld64.lld";assert linker.is_file()
    manifest["files"].append(dict(role="linker",path=str(linker),sha256=sha(linker)))
    # Resolve recursively, permit only this fixed bottle and OS libraries. Missing or
    # external Homebrew dependencies fail instead of installing an unverified version.
    pending=[pathlib.Path(f["path"]) for f in manifest["files"] if f["role"]!="sdk-config"];seen=set()
    dependencies=[]
    while pending:
        path=pending.pop();resolved=path.resolve()
        if resolved in seen:continue
        seen.add(resolved)
        output=run("otool","-L",str(path));dependencies.append(dict(path=str(path),otool=output))
        for line in output.splitlines()[1:]:
            dependency=line.strip().split(" (",1)[0]
            if dependency.startswith(("/usr/lib/","/System/Library/")):continue
            if dependency.startswith("@loader_path/"):dependency=str(path.parent/dependency[len("@loader_path/"):])
            elif dependency.startswith("@rpath/"):dependency=str(sdk/"lib"/dependency[len("@rpath/"):])
            dep=pathlib.Path(dependency).resolve()
            assert dep.is_relative_to(sdk) or dep==plugin.resolve(),"unregistered dependency: "+dependency
            assert dep.is_file(),dependency
            if dep not in seen:
                pending.append(dep)
                if not any(pathlib.Path(f["path"]).resolve()==dep for f in manifest["files"]):manifest["files"].append(dict(role="dependency",path=str(dep),sha256=sha(dep)))
    manifest.update(build_state="ready",source_manifest_sha256=actual["manifest_sha256"],patches=baseline["patches"][:1]+[actual["observation_patch_sha256"]],applied_content_tree_sha256=actual["applied_content_tree_sha256"])
    for entry in manifest["files"]:
        assert sha(entry["path"])==entry["sha256"],"observer file changed during preparation: "+entry["role"]
    assert manifest["manifest_variant"]=="23b-observer-v1" and manifest["build_state"]=="ready"
    target=repo/"core/rust/crates/xiao-codegen-llvm/src/obfuscation/macos.json"
    target.write_text(json.dumps(manifest,indent=2)+"\n")
    (receipt/"compiled-macos-manifest.json").write_text(target.read_text())
    (receipt/"dependencies.json").write_text(json.dumps(dependencies,indent=2)+"\n")
    shutil.copyfile(build/"CMakeCache.txt",receipt/"CMakeCache.txt")
    (receipt/"host.json").write_text(json.dumps(dict(uname=run("uname","-a"),os=run("sw_vers"),xcode=run("xcodebuild","-version"),sdk=run("xcrun","--show-sdk-path"),llvm_config=run(str(sdk/"bin/llvm-config"),"--cxxflags"),manifest_sha256=sha(target),bottle=bottle),indent=2)+"\n")
    with open(os.environ["GITHUB_ENV"],"a") as env:env.write("OBF_SDK="+str(sdk)+"\nOBF_PLUGIN="+str(plugin)+"\n")

if __name__=="__main__":main()

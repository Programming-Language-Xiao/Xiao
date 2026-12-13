"""Prepare the validated Homebrew installation and fixed source; write an explicit CI-local pinned manifest before Rust builds."""
import hashlib,json,os,pathlib,platform,shutil,subprocess,sys

def sha(path):return hashlib.sha256(pathlib.Path(path).read_bytes()).hexdigest()
def run(*args):return subprocess.check_output(args,text=True).strip()
def main():
    assert platform.system()=="Darwin" and platform.machine()=="arm64"
    repo=pathlib.Path(os.environ["GITHUB_WORKSPACE"]);work=pathlib.Path(os.environ["OBF_WORK"]);receipt=pathlib.Path(os.environ["OBF_RECEIPT"])
    work.mkdir(parents=True,exist_ok=True);receipt.mkdir(parents=True,exist_ok=True)
    recipe=repo/"docs/DevDocs/assets/23b/entry-20261213";old=repo/"docs/DevDocs/assets/23a-ollvm/entry-20261213-fix2"
    baseline=json.loads((recipe/"manifest-history/macos-before-fix3.json").read_text())
    observer=json.loads((repo/"core/rust/crates/xiao-codegen-llvm/src/obfuscation/macos.json").read_text())
    assert observer["manifest_variant"]=="23b-observer-v1" and observer["parameters_version"]==1
    archived=json.loads((old/"macos/brew-llvm.json").read_text())["formulae"][0]
    bottle=archived["bottle"]["stable"]["files"]["arm64_sequoia"]
    assert bottle["sha256"]=="c93fada41d7af629c53e6db771d2f64e77ff1a8c9b1b19fdb59bab5003c329a8"
    # Match the previously successful 23A installation path. Homebrew resolves,
    # relocates and links dependencies; never move or manually overwrite Cellar.
    subprocess.run(["brew","install","llvm","cmake","ninja","lld"],check=True)
    sdk=pathlib.Path(run("brew","--prefix","llvm")).resolve()
    assert run(str(sdk/"bin/llvm-config"),"--version")=="23.1.7"
    info=run("brew","info","--json=v2","llvm")
    (receipt/"brew-llvm.json").write_text(info+"\n")
    formula=json.loads(info)["formulae"][0]
    assert formula["versions"]["stable"]==archived["versions"]["stable"]=="23.1.7"
    assert formula["revision"]==archived["revision"]==1
    assert formula["urls"]["stable"]["checksum"]==archived["urls"]["stable"]["checksum"]=="dad1251bcc0b96000c6dc68097b571b7de9794cb77c30c0adbd35d297de6923c"
    assert formula["bottle"]["stable"]["files"]["arm64_sequoia"]["sha256"]==bottle["sha256"]
    assert formula["dependencies"]==archived["dependencies"],"LLVM dependency set drift"
    llvm_installed=next(item for item in formula["installed"] if item["version"]=="23.1.7_1")
    assert llvm_installed["poured_from_bottle"],"LLVM must use the verified bottle route"
    lld_frozen=json.loads((recipe/"macos-lld-source.json").read_text())
    lld_info=run("brew","info","--json=v2","lld")
    (receipt/"brew-lld.json").write_text(lld_info+"\n")
    lld_formula=json.loads(lld_info)["formulae"][0]
    assert lld_formula["versions"]["stable"]==lld_frozen["version"]=="23.1.7","LLD version drift"
    assert lld_formula["revision"]==lld_frozen["revision"]==0,"LLD revision drift"
    assert lld_formula["urls"]["stable"]["checksum"]==lld_frozen["source_sha256"]
    assert lld_formula["bottle"]["stable"]["files"][lld_frozen["bottle_tag"]]["sha256"]==lld_frozen["bottle_sha256"]
    assert lld_formula["dependencies"]==lld_frozen["dependencies"],"LLD dependency drift"
    assert next(item for item in lld_formula["installed"] if item["version"]==lld_frozen["version"])["poured_from_bottle"]
    lld_root=pathlib.Path(run("brew","--prefix","lld")).resolve()
    linker=lld_root/"bin/ld64.lld";assert linker.is_file(),"LLD formula lacks ld64.lld"
    linker_version=run(str(linker),"--version")
    assert "23.1.7" in linker_version.split(),"ld64.lld executable version drift"
    os.environ["PATH"]=str(sdk/"bin")+os.pathsep+os.environ["PATH"]
    versions=run("brew","list","--versions")
    (receipt/"brew-dependencies.txt").write_text(versions+"\n")
    installed=dict(line.split(" ",1) for line in versions.splitlines() if " " in line)
    frozen=dict(line.split(" ",1) for line in (old/"macos/brew-dependencies.txt").read_text().splitlines() if " " in line)
    dependency_roots=[lld_root]
    dependency_info=[]
    # Do not assume a --recursive flag exists. Record the supported command's
    # output plus LLVM's declared runtime dependencies, without claiming this
    # proves every transitive formula/build dependency.
    dependency_output=run("brew","deps","llvm")
    lld_dependency_output=run("brew","deps","lld")
    dependency_names=sorted(set(dependency_output.splitlines()) | set(lld_dependency_output.splitlines()) | set(formula["dependencies"]) | set(lld_formula["dependencies"]))
    (receipt/"brew-dependency-scope.json").write_text(json.dumps(dict(
        command=["brew","deps","llvm"],output=dependency_output,
        declared_runtime_dependencies=formula["dependencies"],checked_names=dependency_names,
        lld_command=["brew","deps","lld"],lld_output=lld_dependency_output,lld_declared_dependencies=lld_formula["dependencies"],
        recursive_formula_closure_verified=False,
        boundary="Checked names must match archived installed versions; otool recursively verifies actual dynamic files. This does not prove a complete transitive formula/build dependency closure; no dependency installation fallback."),indent=2)+"\n")
    for name in dependency_names:
        assert name in frozen and installed.get(name)==frozen[name],"dependency version drift: "+name
        dependency_roots.append(pathlib.Path(run("brew","--prefix",name)).resolve())
        dependency_info.append(json.loads(run("brew","info","--json=v2",name)))
    (receipt/"brew-dependency-formulae.json").write_text(json.dumps(dependency_info,indent=2)+"\n")
    manifest=observer.copy();manifest["files"]=[]
    for entry in baseline["files"]:
        if entry["role"]=="plugin":continue
        relative=pathlib.Path(entry["path"]).relative_to("/opt/homebrew/Cellar/llvm/23.1.7_1")
        path=sdk/relative;assert path.is_file(),str(relative)
        manifest["files"].append(dict(role=entry["role"],path=str(path),sha256=sha(path)))
    manifest["files"].append(dict(role="linker",path=str(linker),sha256=sha(linker)))
    (receipt/"observer-tools-before-build.json").write_text(json.dumps(manifest,indent=2)+"\n")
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
    (receipt/"linker-identity.json").write_text(json.dumps(dict(path=str(linker),resolved_path=str(linker.resolve()),sha256=sha(linker),version=linker_version,source=lld_frozen),indent=2)+"\n")
    # Resolve recursively through LLVM, the version-checked Homebrew dependency
    # closure and OS libraries. Pin every actual dependency file in the manifest.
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
            assert dep.is_relative_to(sdk) or dep==plugin.resolve() or any(dep.is_relative_to(root) for root in dependency_roots),"unregistered dependency: "+dependency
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

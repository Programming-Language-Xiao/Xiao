"""Prepare the validated Homebrew installation and fixed source; write an explicit CI-local pinned manifest before Rust builds."""
import hashlib,json,os,pathlib,platform,shutil,subprocess,sys

def sha(path):return hashlib.sha256(pathlib.Path(path).read_bytes()).hexdigest()
def run(*args):return subprocess.check_output(args,text=True).strip()

def resolve_dependency(dependency,path,sdk,lld_root,executable,fixed_roots):
    """Resolve recorded dyld rpaths, never substitute LLVM/lib for every @rpath."""
    def expand(value,owner=path):
        if value.startswith("@loader_path/"):return owner.parent/value[len("@loader_path/"):]
        if value.startswith("@executable_path/"):return executable.parent/value[len("@executable_path/"):]
        assert not value.startswith("@"),"unsupported dyld path: "+value
        return pathlib.Path(value)
    if dependency.startswith("@rpath/"):
        rpaths=[]
        for owner in dict.fromkeys([path,executable]):
            lines=run("otool","-l",str(owner)).splitlines()
            for i,line in enumerate(lines):
                if line.strip()=="cmd LC_RPATH":
                    record=next((s.strip() for s in lines[i+1:i+4] if s.strip().startswith("path ")),None)
                    assert record is not None,"malformed LC_RPATH"
                    rpaths.append(expand(record[5:].rsplit(" (offset ",1)[0],owner))
        candidates=[root/dependency[len("@rpath/"):] for root in rpaths]
        dep=next((candidate.resolve() for candidate in candidates if candidate.is_file()),None)
        assert dep is not None,"unresolved dyld dependency: "+dependency+"; candidates="+str(candidates)
    else:dep=expand(dependency).resolve()
    assert dep.is_file(),"missing dependency: "+str(dep)
    assert any(dep.is_relative_to(root) for root in fixed_roots),"unregistered dependency: "+str(dep)
    if dep.name.startswith("liblld"):
        assert dep.is_relative_to(lld_root),"liblld library outside fixed lld keg: "+str(dep)
    return dep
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
    assert lld_root.name=="23.1.7" and lld_root.parent.name=="lld","LLD keg identity drift"
    lld_inventory=run("brew","list","--verbose","lld")
    (receipt/"lld-file-inventory.txt").write_text(lld_inventory+"\n")
    lld_libraries=[]
    for filename in lld_inventory.splitlines():
        path=pathlib.Path(filename)
        if path.name.startswith("liblld") and path.suffix==".dylib":
            assert path.is_file() and path.resolve().is_relative_to(lld_root),"invalid lld library ownership: "+filename
            lld_libraries.append(dict(path=str(path),resolved_path=str(path.resolve()),sha256=sha(path)))
    (receipt/"lld-library-ownership.json").write_text(json.dumps(dict(keg=str(lld_root),version=lld_frozen["version"],revision=lld_frozen["revision"],bottle_sha256=lld_frozen["bottle_sha256"],libraries=lld_libraries),indent=2)+"\n")
    linker=lld_root/"bin/ld64.lld";assert linker.is_file(),"LLD formula lacks ld64.lld"
    linker_version=run(str(linker),"--version")
    assert "23.1.7" in linker_version.split(),"ld64.lld executable version drift"
    os.environ["PATH"]=str(sdk/"bin")+os.pathsep+os.environ["PATH"]
    versions=run("brew","list","--versions")
    (receipt/"brew-dependencies.txt").write_text(versions+"\n")
    closure=json.loads((recipe/"macos-formula-closure.json").read_text())
    pins=closure["formulae"];pending=["llvm","lld"];checked={};roots=[]
    while pending:
        name=pending.pop()
        if name in checked:continue
        assert name in pins,"unfrozen formula dependency: "+name
        pin=pins[name]
        metadata=json.loads(run("brew","info","--json=v2",name))
        current=metadata["formulae"][0]
        assert current["name"]==name
        assert current["versions"]["stable"]==pin["version"] and current["revision"]==pin["revision"],"formula version drift: "+name
        assert current["urls"]["stable"]["checksum"]==pin["source_sha256"],"formula source drift: "+name
        assert current["bottle"]["stable"]["files"][closure["bottle_tag"]]["sha256"]==pin["bottle_sha256"],"formula bottle drift: "+name
        assert sorted(current["dependencies"])==sorted(pin["dependencies"]),"formula dependency edge drift: "+name
        keg_version=pin["version"]+("_"+str(pin["revision"]) if pin["revision"] else "")
        installed=next(item for item in current["installed"] if item["version"]==keg_version)
        assert installed["poured_from_bottle"],"non-bottle formula: "+name
        root=pathlib.Path(run("brew","--prefix",name)).resolve()
        assert root.name==keg_version and root.parent.name==name,"formula keg drift: "+name
        declared=run("brew","deps",name).splitlines()
        assert set(pin["dependencies"]).issubset(declared),"brew dependency query incomplete: "+name
        assert all(dep in pins for dep in declared),"brew query has unpinned dependency: "+name
        roots.append(dict(formula=name,path=str(root),version=pin["version"],revision=pin["revision"],bottle_sha256=pin["bottle_sha256"],source_sha256=pin["source_sha256"]))
        checked[name]=dict(info=metadata,brew_deps=declared)
        pending+=current["dependencies"]
        (receipt/"brew-dependency-formulae.json").write_text(json.dumps(checked,indent=2)+"\n")
        (receipt/"dependency-roots.json").write_text(json.dumps(roots,indent=2)+"\n")
    assert set(checked)==set(pins),"frozen closure has unreachable formulae"
    fixed_roots=[pathlib.Path(entry["path"]) for entry in roots]
    (receipt/"brew-dependency-scope.json").write_text(json.dumps(dict(
        runtime_formula_closure_verified=True,build_test_formula_closure_verified=False,
        frozen_closure_sha256=sha(recipe/"macos-formula-closure.json"),checked_formulae=sorted(checked),
        boundary="Runtime dependency edges recursively traversed and pinned; no runtime metadata auto-acceptance or install fallback."),indent=2)+"\n")
    manifest=observer.copy();manifest["files"]=[]
    sdk_root=pathlib.Path(run("xcrun","--show-sdk-path")).resolve()
    manifest["link_directories"]=[str(sdk_root/"usr/lib")]
    resolv=sdk_root/"usr/lib/libresolv.tbd"
    manifest["http_link_inputs"]=[str(resolv)] if resolv.is_file() else []
    tapi_samples={}
    for name in ["libSystem", "libc", "libm", "libresolv", "libc++"]:
        path=sdk_root/"usr/lib"/(name+".tbd")
        if path.is_file():
            data=path.read_bytes()
            tapi_samples[str(path)]=dict(size=len(data),sha256=sha(path),schema_count=sum(line=="--- !tapi-tbd" for line in data.decode("utf-8",errors="replace").splitlines()),first_40_lines=data.decode("utf-8",errors="replace").splitlines()[:40],field_lines=[line for line in data.decode("utf-8",errors="replace").splitlines() if line.startswith(("--- ","tbd-version:","targets:","install-name:","archs:","platform:"))])
            tapi_samples[str(path)]["indented_key_lines"]=[dict(leading_spaces=len(line)-len(line.lstrip(" ")),line=line[:120]) for line in data.decode("utf-8",errors="replace").splitlines() if not line.startswith(("tbd-version:","targets:","install-name:")) and line.lstrip().startswith(("tbd-version:","targets:","install-name:"))][:20]
        else:tapi_samples[str(path)]=None
    (receipt/"tapi-samples.json").write_text(json.dumps(tapi_samples,indent=2)+"\n",encoding="utf-8")
    startup_probes=[]
    for key,names in [("link_inputs_before",["crt1.o","crti.o"]),("link_inputs_after",["crtn.o"])]:
        manifest[key]=[]
        for name in names:
            path=sdk_root/"usr/lib"/name
            exists=path.is_file()
            startup_probes.append(dict(path=str(path),exists=exists,placement=key,sha256=sha(path) if exists else None))
            if exists:manifest[key].append(str(path))
    startup_record=dict(sdk=str(sdk_root),probes=startup_probes,
        link_inputs_before=manifest["link_inputs_before"],link_inputs_after=manifest["link_inputs_after"])
    print("SDK startup object probe: "+json.dumps(startup_record),flush=True)
    (receipt/"startup-object-probe.json").write_text(json.dumps(startup_record,indent=2)+"\n")
    closure_record=receipt/"fixed-runtime-formula-closure.json"
    closure_record.write_bytes((recipe/"macos-formula-closure.json").read_bytes())
    manifest["files"].append(dict(role="formula-closure",path=str(closure_record),sha256=sha(closure_record)))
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
    # Only fixed runtime formula kegs and system libraries are admitted.
    pending=[pathlib.Path(f["path"]) for f in manifest["files"] if f["role"] not in ["sdk-config","formula-closure"]];seen=set()
    dependencies=[]
    while pending:
        path=pending.pop();resolved=path.resolve()
        if resolved in seen:continue
        seen.add(resolved)
        output=run("otool","-L",str(path));record=dict(path=str(path),sha256=sha(path),otool=output,resolved_dependencies=[]);dependencies.append(record)
        for line in output.splitlines()[1:]:
            dependency=line.strip().split(" (",1)[0]
            if dependency.startswith(("/usr/lib/","/System/Library/")):continue
            dep=resolve_dependency(dependency,path,sdk,lld_root,linker if path.resolve().is_relative_to(lld_root) else sdk/"bin/opt",fixed_roots)
            record["resolved_dependencies"].append(dict(install_name=dependency,path=str(dep),sha256=sha(dep),owner=next(root["formula"] for root in roots if dep.is_relative_to(pathlib.Path(root["path"])))))
            (receipt/"dependencies.json").write_text(json.dumps(dependencies,indent=2)+"\n")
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

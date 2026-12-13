"""Strict LF checkout and ordered archived patches, then explicit historical byte materialization."""
import argparse, hashlib, json, pathlib, subprocess

COMMIT = "fd20aaf2f8a14097b16552c0f8d7422cbe6105f1"
def sha(data): return hashlib.sha256(data).hexdigest()
def main():
    parser=argparse.ArgumentParser()
    for key in ["source","destination","receipt"]: parser.add_argument("--"+key,required=True)
    parser.add_argument("--cmake-patch")
    args=parser.parse_args()
    recipe=pathlib.Path(__file__).resolve().parent
    destination=pathlib.Path(args.destination).resolve()
    receipt=pathlib.Path(args.receipt).resolve();receipt.mkdir(parents=True,exist_ok=True)
    assert not destination.exists(), "destination must be exclusive"
    subprocess.run(["git","init",str(destination)],check=True)
    subprocess.run(["git","-C",str(destination),"config","core.autocrlf","false"],check=True)
    subprocess.run(["git","-C",str(destination),"config","core.eol","lf"],check=True)
    subprocess.run(["git","-C",str(destination),"fetch","--depth=1",str(pathlib.Path(args.source).resolve()),COMMIT],check=True)
    subprocess.run(["git","-C",str(destination),"checkout","--detach","FETCH_HEAD"],check=True)
    names=subprocess.check_output(["git","-C",str(destination),"ls-tree","-r","--name-only",COMMIT],text=True).splitlines()
    original=json.loads((recipe.parents[1]/"23a-ollvm/entry-20261213-fix2/source/files.json").read_text(encoding="utf-8"))
    assert len(names)==len(original)==282
    for entry in original:
        assert sha((destination/entry["path"]).read_bytes())==entry["sha256"],entry["path"]
    cmake=pathlib.Path(args.cmake_patch).resolve() if args.cmake_patch else recipe.parents[1]/"23a-ollvm/entry-20261213-fix2/xollvm-cmake.patch"
    patches=[cmake,recipe/"xollvm-observation.patch"]
    patch_records=[]
    for number,patch in enumerate(patches):
        data=patch.read_bytes().replace(b"\r\n",b"\n")
        local=receipt/(str(number+1)+"-apply.patch");local.write_bytes(data)
        subprocess.run(["git","-C",str(destination),"apply","--check",str(local)],check=True)
        subprocess.run(["git","-C",str(destination),"apply",str(local)],check=True)
        patch_records.append(dict(path=patch.name,archived_sha256=sha(patch.read_bytes()),lf_application_sha256=sha(data)))
    lf_files=[dict(path=n,sha256=sha((destination/n).read_bytes())) for n in names]
    # Preserve the already-tested observer binary/source identity across hosts.
    # This byte conversion is AFTER strict patch application and changes no text.
    # Existing manifest explicitly contains CRLF for untouched files and CMake,
    # and LF for the six observed files. Never rely on host git autocrlf behavior.
    expected=json.loads((recipe/"source-files.json").read_text(encoding="utf-8"))
    for entry in expected:
        path=destination/entry["path"];data=path.read_bytes()
        if sha(data)!=entry["sha256"] and not entry["changed_in_23b"]: data=data.replace(b"\r\n",b"\n").replace(b"\n",b"\r\n")
        path.write_bytes(data)
        assert sha(data)==entry["sha256"] and len(data)==entry["bytes"],entry["path"]
    for name in ["source-files.json","source-identity.json","xollvm-observation.patch"]:
        data=(recipe/name).read_bytes()
        if (receipt/name).resolve()!=(recipe/name).resolve(): (receipt/name).write_bytes(data)
    materialization=dict(commit=COMMIT,checkout="git init; core.autocrlf=false; core.eol=lf; fetch fixed commit; checkout --detach FETCH_HEAD",patches=patch_records,
        strict_apply=True,ignore_whitespace=False,lf_tree_sha256=sha("".join(e["path"]+"\0"+e["sha256"]+"\n" for e in lf_files).encode()),
        final_materialization="explicit CRLF for unchanged files including CMake, LF for six observation files; after strict LF patch application",
        final_identity=json.loads((recipe/"source-identity.json").read_text(encoding="utf-8")))
    (receipt/"materialization-identity.json").write_bytes((json.dumps(materialization,indent=2)+"\n").encode("utf-8"))
    print(json.dumps(materialization))
if __name__=="__main__": main()

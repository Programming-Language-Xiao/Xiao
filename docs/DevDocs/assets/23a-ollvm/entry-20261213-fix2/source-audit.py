"""Pin tree, archive license and exact Git blob SHA256; no legal inference."""
import argparse
import hashlib
import json
import pathlib
import subprocess

COMMIT='fd20aaf2f8a14097b16552c0f8d7422cbe6105f1'
TREE='c18e4bc9fc2b770f7957dbbedddb15b32c7910ed'

def main():
    p=argparse.ArgumentParser();p.add_argument('--source',required=True);p.add_argument('--out',required=True)
    a=p.parse_args();out=pathlib.Path(a.out);out.mkdir(parents=True,exist_ok=True)
    def git(*args):
        return subprocess.run(['git','-C',a.source,*args],capture_output=True,check=True).stdout
    assert git('rev-parse','HEAD').decode().strip()==COMMIT
    assert git('rev-parse','HEAD^{tree}').decode().strip()==TREE
    rows=[]
    for name in git('ls-tree','-r','--name-only',COMMIT).decode().splitlines():
        data=git('show',COMMIT+':'+name)
        text=data.decode(errors='replace')
        notices=[s.strip() for s in text.splitlines() if any(k in s.lower() for k in
            ['copyright','spdx-license','license','github.com/','obfuscator-llvm'])]
        rows.append(dict(path=name,sha256=hashlib.sha256(data).hexdigest(),bytes=len(data),
                         declarations=notices[:30],provenance_signed_off=False))
        if pathlib.PurePosixPath(name).name.lower().startswith(('license','notice','copying')):
            dst=out/'licenses'/name;dst.parent.mkdir(parents=True,exist_ok=True);dst.write_bytes(data)
    (out/'files.json').write_text(json.dumps(rows,ensure_ascii=False,indent=2),encoding='utf8')
    identity=dict(commit=COMMIT,tree=TREE,tags=git('tag','--points-at',COMMIT).decode().splitlines(),
                  dirty=git('status','--short').decode(),files=len(rows),
                  without_declarations=sum(not r['declarations'] for r in rows),
                  root_license_is_not_per_file_provenance=True)
    (out/'identity.json').write_text(json.dumps(identity,indent=2),encoding='utf8')

if __name__=='__main__': main()

"""Per-file content/history audit; never infer authorship from absence in LLVM."""
import argparse
import collections
import difflib
import gzip
import hashlib
import json
import pathlib
import re
import subprocess
import tarfile

COMMIT='fd20aaf2f8a14097b16552c0f8d7422cbe6105f1'
TAR_SHA='dad1251bcc0b96000c6dc68097b571b7de9794cb77c30c0adbd35d297de6923c'
def sha(data): return hashlib.sha256(data).hexdigest()
def header(data):
    text=data.decode('utf8',errors='replace')
    return [dict(line=i,text=s) for i,s in enumerate(text.splitlines(),1)
            if re.search(r'copyright|SPDX-License-Identifier|licensed under|license\.txt|license-.*txt|llvm.org/LICENSE',s,re.I)]
def main():
    p=argparse.ArgumentParser();p.add_argument('--source',required=True);p.add_argument('--tar',required=True)
    a=p.parse_args();root=pathlib.Path(__file__).resolve().parent;out=root/'source/audit-llvm23'
    out.mkdir(parents=True,exist_ok=True)
    def git(*args,check=True):
        return subprocess.run(['git','-C',a.source,*args],capture_output=True,check=check).stdout
    assert git('rev-parse','HEAD').decode().strip()==COMMIT
    archive=pathlib.Path(a.tar)
    assert hashlib.file_digest(archive.open('rb'),'sha256').hexdigest()==TAR_SHA
    inventory=json.loads((root/'source/files.json').read_text())
    blobs={r['path']:git('show',COMMIT+':'+r['path']) for r in inventory}
    basenames={pathlib.PurePosixPath(n).name for n in blobs}
    index={};hashes=collections.defaultdict(list);bybase=collections.defaultdict(list);saved={}
    with tarfile.open(archive,'r|xz') as tar:
        for member in tar:
            if not member.isfile(): continue
            name=member.name.split('/',1)[1]
            data=tar.extractfile(member).read();digest=sha(data)
            index[name]=dict(sha256=digest,bytes=len(data));hashes[digest].append(name)
            base=pathlib.PurePosixPath(name).name
            if base in basenames:
                bybase[base].append(name);saved[name]=data
    rows=[]
    for entry in inventory:
        name=entry['path'];data=blobs[name];assert sha(data)==entry['sha256']
        # Explicit rooted mappings: no basename-only match is an origin assertion.
        mapped=[name,'llvm/'+name]
        if '/' not in name and name.endswith('.cpp'):
            mapped.append('llvm/lib/Transforms/Obfuscator/'+name)
        samepaths=[n for n in dict.fromkeys(mapped) if n in index]
        exact=[n for n in samepaths if index[n]['sha256']==sha(data)]
        anyexact=hashes.get(sha(data),[])
        candidates=bybase.get(pathlib.PurePosixPath(name).name,[])
        history=git('log',COMMIT,'--follow','--format=%H%x09%aI%x09%an%x09%s','--',name).decode(errors='replace').splitlines()
        assert history,name
        first=history[-1].split('\t',3);firstcommit=first[0]
        # Earliest --follow entry can use an old path. Locate it explicitly.
        oldpath=name
        firstdata=git('show',firstcommit+':'+oldpath,check=False)
        lookup_ok=bool(firstdata) or not data
        if not lookup_ok:
            # --follow can cross rename/copy detection to a different basename.
            traced=git('log',COMMIT,'--follow','--format=COMMIT %H','--name-status','--',name).decode()
            tail=traced.split('COMMIT '+firstcommit,1)[1].split('COMMIT ',1)[0]
            statuses=[s.split('\t') for s in tail.splitlines() if '\t' in s]
            possible=[s[-1] for s in statuses if s[0]=='A']
            if len(possible)==1:
                oldpath=possible[0];firstdata=git('show',firstcommit+':'+oldpath);lookup_ok=True
        patch=None
        if lookup_ok and firstdata!=data and b'\0' not in data and b'\0' not in firstdata:
            diff=''.join(difflib.unified_diff(firstdata.decode(errors='replace').splitlines(True),
                data.decode(errors='replace').splitlines(True),fromfile=firstcommit+':'+oldpath,tofile=COMMIT+':'+name))
            target=out/'history-patches'/(name+'.diff.gz');target.parent.mkdir(parents=True,exist_ok=True)
            target.write_bytes(gzip.compress(diff.encode(),mtime=0));patch=dict(path=target.relative_to(root).as_posix(),sha256=sha(target.read_bytes()))
        llvmcomparisons=[]
        for candidate in samepaths:
            original=saved[candidate]
            rec=dict(path=candidate,**index[candidate],license_header=header(original),content_equal=original==data,
                     origin_proven=False,reason='same logical path is comparison evidence, not a derivation claim')
            if original!=data and b'\0' not in data and b'\0' not in original:
                diff=''.join(difflib.unified_diff(original.decode(errors='replace').splitlines(True),data.decode(errors='replace').splitlines(True),
                    fromfile='llvmorg-23.1.7/'+candidate,tofile=COMMIT+'/'+name))
                target=out/'llvm-comparison-patches'/(name+'--'+candidate.replace('/','_')+'.diff.gz')
                target.parent.mkdir(parents=True,exist_ok=True);target.write_bytes(gzip.compress(diff.encode(),mtime=0))
                rec['comparison_patch']=dict(path=target.relative_to(root).as_posix(),sha256=sha(target.read_bytes()))
            llvmcomparisons.append(rec)
        trivial=len(data.strip())<32
        content_closed=bool(exact) and not trivial
        status='upstream_same_path_sha256_match' if exact else 'xollvm_repository_tracked_origin_unproven'
        risk='low-content-match' if content_closed else ('high' if name.endswith(('.cpp','.h','.c','.inc')) or name.endswith(('.png','.svg')) else 'medium')
        rows.append(dict(path=name,sha256=sha(data),bytes=len(data),status=status,
            content_mapping_closed=content_closed,provenance_signed_off=False,risk=risk,
            llvm_same_path_comparisons=llvmcomparisons,llvm_any_path_exact=anyexact,
            llvm_basename_candidates=[dict(path=n,**index[n]) for n in candidates],
            llvm_scope='entire official source archive exact-hash search; explicit same-path mappings; basename candidate search only',
            current_license_header=header(data),root_license='Apache-2.0 WITH LLVM-exception + legacy NCSA text; file coverage unproven',
            repository_first_seen=dict(commit=firstcommit,date=first[1],author=first[2],subject=first[3],path=oldpath,
                blob_available=lookup_ok,sha256=sha(firstdata) if lookup_ok else None,license_header=header(firstdata) if lookup_ok else [],
                origin='earliest reachable xollvm repository content, NOT proof of original author'),
            repository_revision_count=len(history),last_change=history[0],history_patch=patch,
            inheritance=dict(proven=content_closed,llvm_header_preserved=bool(exact) and header(data)==header(saved[exact[0]]),
                gap=None if content_closed else 'No evidenced LLVM23 source derivation/author/import map; repository root license alone does not establish inherited notices'),
            gap='release responsibility and scope approval pending' if content_closed else
                'maintainer must supply original author/project/revision/license, import/rewriting diff, notice retention and authorization; historical OLLVM/third-party origins not excluded'))
    identity=dict(llvm_release='llvmorg-23.1.7',source_url='https://github.com/llvm/llvm-project/releases/download/llvmorg-23.1.7/llvm-project-23.1.7.src.tar.xz',
        archive_sha256=TAR_SHA,archive_bytes=archive.stat().st_size,official_files_scanned=len(index),
        verification='full archive SHA256 matched previously pinned GitHub release digest; GPG/attestation not verified in this audit',
        xollvm_commit=COMMIT,xollvm_tree=git('rev-parse',COMMIT+'^{tree}').decode().strip())
    (out/'baseline.json').write_text(json.dumps(identity,indent=2))
    (out/'files.json').write_text(json.dumps(rows,ensure_ascii=False,indent=2),encoding='utf8')
    summary=dict(files=len(rows),content_closed=sum(r['content_mapping_closed'] for r in rows),
        content_pending=sum(not r['content_mapping_closed'] for r in rows),provenance_approved=0,
        statuses=dict(collections.Counter(r['status'] for r in rows)),risks=dict(collections.Counter(r['risk'] for r in rows)),
        history_patches=sum(r['history_patch'] is not None for r in rows),baseline=identity)
    (out/'summary.json').write_text(json.dumps(summary,indent=2));print(json.dumps(summary,indent=2))
if __name__=='__main__':main()

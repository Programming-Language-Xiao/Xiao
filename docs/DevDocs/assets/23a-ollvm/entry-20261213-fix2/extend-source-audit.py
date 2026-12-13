"""Exact-content historical LLVM/fork/history search; no authorship inference."""
import base64,collections,concurrent.futures,difflib,gzip,hashlib,json,pathlib,subprocess,tarfile,time,urllib.request
ROOT=pathlib.Path(__file__).resolve().parent
OUT=ROOT/'source/audit-llvm23/extended'
WORK=pathlib.Path('D:/Temp/xiao-source-audit')
SRC='D:/Temp/xiao-23a/xollvm'
FIX='fd20aaf2f8a14097b16552c0f8d7422cbe6105f1'
FORK='edd79f804a4cdd32dde27c24d2c42fb5d1e131c9'
def git(*args):return subprocess.check_output(['git','-C',SRC,*args])
def sha(b):return hashlib.sha256(b).hexdigest()
def get(url):
    for attempt in range(3):
        try:return urllib.request.urlopen(url,timeout=45).read()
        except Exception:
            if attempt==2:raise
def main():
    OUT.mkdir(parents=True,exist_ok=True)
    rows=json.loads((ROOT/'source/audit-llvm23/files.json').read_text(encoding='utf8'))
    blobs={r['path']:git('show',FIX+':'+r['path']) for r in rows}
    targets=collections.defaultdict(list)
    for r in rows:targets[r['sha256']].append(r['path'])
    sources=[]
    for version in ['14.0.6','17.0.6']:
        cache=WORK/('scan-'+version+'.json')
        if cache.exists():
            cached=json.loads(cache.read_text());sources.append(cached['identity'])
            for r in rows:r.setdefault('historical_llvm_hits',[]).extend(cached['matches'].get(r['sha256'],[]))
            continue
        path=WORK/f'llvm-project-{version}.src.tar.xz'
        matches=collections.defaultdict(list);count=0
        with tarfile.open(path,'r|xz') as tar:
            for m in tar:
                if not m.isfile():continue
                data=tar.extractfile(m).read();count+=1;digest=sha(data)
                if digest in targets:
                    matches[digest].append(dict(repository='llvm/llvm-project',tag='llvmorg-'+version,
                        path=m.name.split('/',1)[1],sha256=digest,bytes=len(data),method='full archive SHA256 scan'))
        identity=dict(version=version,url=f'https://github.com/llvm/llvm-project/releases/download/llvmorg-{version}/{path.name}',
            archive_sha256=hashlib.file_digest(path.open('rb'),'sha256').hexdigest(),bytes=path.stat().st_size,
            files_scanned=count,signature_verified=False)
        sources.append(identity)
        cache.write_text(json.dumps(dict(identity=identity,matches=matches)))
        for r in rows:r.setdefault('historical_llvm_hits',[]).extend(matches.get(r['sha256'],[]))
    assert git('rev-parse','--is-shallow-repository').strip()==b'false'
    commits=git('rev-list','--all').decode().splitlines()
    # Search every reachable historical tree by exact Git blob, retain each matching commit/path.
    oids={r['path']:hashlib.sha1(b'blob '+str(len(blobs[r['path']])).encode()+b'\0'+blobs[r['path']]).hexdigest() for r in rows}
    wanted=set(oids.values());hits=collections.defaultdict(list)
    for commit in commits:
        for line in git('ls-tree','-r',commit).decode().splitlines():
            meta,path=line.split('\t',1);_,kind,oid=meta.split()
            if kind=='blob' and oid in wanted:hits[oid].append(dict(commit=commit,path=path))
    history={oid:dict(matches=len(v),commits=sorted({h['commit'] for h in v}),paths=sorted({h['path'] for h in v}),occurrences=v) for oid,v in hits.items()}
    (OUT/'history-blob-hits.json.gz').write_bytes(gzip.compress(json.dumps(history).encode(),mtime=0))
    tree=json.loads((WORK/'author-fork-llvm-tree.json').read_text())
    forkindex=collections.defaultdict(list)
    for item in tree['tree']:
        if item['type']=='blob':forkindex[item['sha']].append('llvm/'+item['path'])
    errors=[]
    def candidate(row):
        n=row['path']
        if n.startswith('include/'):return 'llvm/'+n
        if n.endswith(('.cpp','.h','.c','.inc','.py')) and (n.split('/')[0] in ['ADec','aes_stub'] or '/' not in n):return 'llvm/lib/Transforms/Obfuscator/'+n
        return None
    def compare(row):
        n=row['path'];path=candidate(row)
        if not path:return None
        try:
            cache=WORK/'fork-files'/path
            if cache.exists():data=cache.read_bytes()
            else:
                response=json.loads(get(f'https://api.github.com/repos/und3ath/ollvm/contents/{path}?ref={FORK}'))
                data=base64.b64decode(response['content']);cache.parent.mkdir(parents=True,exist_ok=True);cache.write_bytes(data)
            b=blobs[n];old=sha(data)
            record=dict(repository='und3ath/ollvm',commit=FORK,path=path,original_sha256=old,current_sha256=sha(b),
                exact=data==b,license_header=[dict(line=i,text=s) for i,s in enumerate(data.decode(errors='replace').splitlines(),1)
                    if any(k in s.lower() for k in ['copyright','spdx-license','license.txt','licensed under'])],
                derivation_proven=False,inheritance='same-author fork content correspondence; original authorship/notice authority still unproven')
            if data!=b:
                diff=''.join(difflib.unified_diff(data.decode(errors='replace').splitlines(True),b.decode(errors='replace').splitlines(True),
                    fromfile=FORK+':'+path,tofile=FIX+':'+n))
                p=OUT/'fork-patches'/(n+'.diff.gz');p.parent.mkdir(parents=True,exist_ok=True);p.write_bytes(gzip.compress(diff.encode(),mtime=0))
                record.update(patch=p.relative_to(ROOT).as_posix(),patch_sha256=sha(p.read_bytes()),
                    added_lines=sum(s.startswith('+') and not s.startswith('+++') for s in diff.splitlines()),
                    removed_lines=sum(s.startswith('-') and not s.startswith('---') for s in diff.splitlines()))
            return record
        except Exception as e:return dict(path=path,fetch_failed=str(e),not_found_is_not_self_owned=True)
    with concurrent.futures.ThreadPoolExecutor(max_workers=8) as pool:comparisons=list(pool.map(compare,rows))
    for row,comparison in zip(rows,comparisons):
        n=row['path'];oid=oids[n];row['current_git_blob']=oid
        row['xollvm_full_history_search']=dict(non_shallow=True,commits_scanned=len(commits),matching_commits=len(history.get(oid,{}).get('commits',[])),
            index='history-blob-hits.json.gz',original_authority_proven=False)
        forkpaths=forkindex.get(oid,[])
        # Empty files are non-discriminating and never provenance closure.
        row['author_fork_exact_hits']=[dict(repository='und3ath/ollvm',commit=FORK,path=p,git_blob=oid,sha256=row['sha256'],
            discriminating=row['bytes']>=32) for p in forkpaths]
        row['author_fork_comparison']=comparison
        row['extended_sources_attempted']=['LLVM23.1.7 full-source scan','LLVM14.0.6 full-source scan','LLVM17.0.6 full-source scan',
            f'xollvm non-shallow all {len(commits)} reachable commit trees','und3ath public repositories page (23 repositories)',
            'und3ath/ollvm frozen LLVM subtree (truncated: exact positives only)','fork raw fixed-commit mapped files when applicable',
            'fork Obfuscator path commits API (19 records; no full fork history claim)']
        row['content_correspondence_closed']=row['content_mapping_closed'] or bool(row.get('historical_llvm_hits')) and row['bytes']>=32 or bool(forkpaths) and row['bytes']>=32
        row['external_origin_proven']=row['content_mapping_closed'] # only prior official license content, not grant authority
        row['provenance_signed_off']=False;row['self_authorship_proven']=False
        row['extended_status']='external_exact_content_correspondence' if row['content_correspondence_closed'] else (
            'same_author_fork_modified_candidate' if comparison and 'original_sha256' in comparison else 'origin_unproven_after_listed_searches')
        row['extended_gap']='same-author duplication does not establish which repo originated code or pre-import license; maintainer original-source/notice map and named review required'
    for name in ['author-repos.json','repo-meta.json','author-ollvm-meta.json','author-fork-head.json','author-fork-path-commits.json']:
        (OUT/name).write_bytes((WORK/name).read_bytes())
    summary=dict(files=282,content_correspondence_closed=sum(bool(r['content_correspondence_closed']) for r in rows),
        correspondence_pending=sum(not r['content_correspondence_closed'] for r in rows),independent_original_authorship_closed=0,
        release_signoffs=0,self_owned_proven=0,history_commits_scanned=len(commits),historical_sources=sources,
        fork_commit=FORK,fork_tree_truncated=tree.get('truncated'),
        fork_exact_discriminating=sum(bool(r['author_fork_exact_hits']) and r['bytes']>=32 for r in rows),
        fork_comparisons=sum(bool(c and 'original_sha256' in c) for c in comparisons),
        statuses=dict(collections.Counter(r['extended_status'] for r in rows)))
    (OUT/'files.json').write_text(json.dumps(rows,ensure_ascii=False,indent=2),encoding='utf8')
    (OUT/'summary.json').write_text(json.dumps(summary,indent=2));print(json.dumps(summary,indent=2))
if __name__=='__main__':main()

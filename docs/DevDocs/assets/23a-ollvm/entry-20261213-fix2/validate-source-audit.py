"""Check exhaustive audit linkage and retained patch payloads, not legal approval."""
import gzip
import hashlib
import json
import pathlib
import subprocess

root=pathlib.Path(__file__).resolve().parent
out=root/'source/audit-llvm23'
rows=json.loads((out/'files.json').read_text(encoding='utf8'))
inventory=json.loads((root/'source/files.json').read_text())
assert len(rows)==len(inventory)==282
assert {r['path']:r['sha256'] for r in rows}=={r['path']:r['sha256'] for r in inventory}
assert all(r['repository_first_seen']['blob_available'] for r in rows)
assert not any(r['provenance_signed_off'] or r['self_authorship_proven'] for r in rows)
patches=0
for row in rows:
    references=[row['history_patch']] if row['history_patch'] else []
    references += [c['comparison_patch'] for c in row['llvm_same_path_comparisons'] if 'comparison_patch' in c]
    for ref in references:
        data=(root/ref['path']).read_bytes()
        assert hashlib.sha256(data).hexdigest()==ref['sha256']
        text=gzip.decompress(data).decode()
        assert text.startswith('--- ') and '\n+++ ' in text
        patches+=1
    first=row['repository_first_seen']
    data=subprocess.check_output(['git','-C','D:/Temp/xiao-23a/xollvm','show',first['commit']+':'+first['path']])
    assert hashlib.sha256(data).hexdigest()==first['sha256'],row['path']
summary=json.loads((out/'summary.json').read_text())
assert summary['content_closed']+summary['content_pending']==282
assert summary['content_closed']==sum(r['content_mapping_closed'] for r in rows)
result=dict(files=282,original_git_blobs_verified=282,patches_verified=patches,
    content_closed=summary['content_closed'],content_pending=summary['content_pending'],
    provenance_approvals=0,scope='inventory/hash/patch/history referential consistency; no legal signoff')
(out/'validation.json').write_text(json.dumps(result,indent=2))
print(json.dumps(result,indent=2))

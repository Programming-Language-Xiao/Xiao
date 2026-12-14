"""Read-only evidence verification; writes only this review's logs."""
import collections
import hashlib
import json
import pathlib
import subprocess

ROOT = pathlib.Path(__file__).resolve().parents[7]
BASE = ROOT / 'docs/DevDocs/assets/23b/entry-20261213'
OUT = BASE / 'review/logs'
sha = lambda b: hashlib.sha256(b).hexdigest()
inventory = []
for folder in [BASE, ROOT / 'docs/DevDocs/assets/23a-ollvm']:
    for p in sorted(folder.rglob('*')):
        if not p.is_file() or 'review' in p.relative_to(folder).parts:
            continue
        if p.suffix not in ['.json', '.md', '.patch']:
            continue
        data = p.read_bytes()
        if p.suffix == '.json':
            json.loads(data.decode('utf-8-sig'))
        inventory.append(dict(path=p.relative_to(ROOT).as_posix(), bytes=len(data), sha256=sha(data)))
result = {'head': subprocess.check_output(['git','rev-parse','HEAD'], cwd=ROOT, text=True).strip(), 'evidence_files_read': len(inventory)}
identity = json.loads((BASE/'source-identity.json').read_text())
files = json.loads((BASE/'source-files.json').read_text())
result['source'] = dict(count=len(files), observation_patch_matches=sha((BASE/'xollvm-observation.patch').read_bytes())==identity['observation_patch_sha256'], manifest_matches=sha((BASE/'source-files.json').read_bytes())==identity['manifest_sha256'], tree_matches=sha(''.join(e['path']+'\0'+e['sha256']+'\n' for e in files).encode())==identity['applied_content_tree_sha256'], changed=[e['path'] for e in files if e['changed_in_23b']])
local = pathlib.Path('D:/Temp/xiao-23b-observer-source3')
result['source']['local_materialized_mismatches'] = [e['path'] for e in files if not (local/e['path']).is_file() or sha((local/e['path']).read_bytes()) != e['sha256']]
result['matrices'] = {}
for name in ['windows-three-product-matrix.json','linux-three-product-matrix.json','macos/product.json']:
    obj=json.loads((BASE/name).read_text()); rows=obj['records']
    rows=[r for r in rows if 'passes' in r and 'level' in r]
    if name == 'macos/product.json':
        rows=rows[:96]  # nine subsequent CLI checks are not matrix cells
    result['matrices'][name] = dict(rows=len(rows), plain=sum(not r['passes'] for r in rows), obfuscated_success=sum(bool(r['passes']) and r.get('exit')==0 for r in rows), codes=dict(collections.Counter(r['code'] for r in rows if r.get('code'))), success_without_semantic_equal=[r['case'] for r in rows if r['passes'] and r.get('exit')==0 and r.get('semantic_equal') is not True], rejection_without_old_preserved=[r['case'] for r in rows if r.get('code') and r.get('old_preserved') is not True])
result['equivalence'] = {}
for platform in ['windows','linux']:
    rows=json.loads((BASE/(platform+'-observer-equivalence.json')).read_text())['records']
    result['equivalence'][platform]=dict(rows=len(rows), identical=sum(r.get('ir_identical') is True for r in rows))
receipt=json.loads((BASE/'macos/import-receipt.json').read_text())
result['macos_import']=[dict(path=e['path'], matches=sha((BASE/'macos'/e['path']).read_bytes())==e['sha256'] and (BASE/'macos'/e['path']).stat().st_size==e['bytes']) for e in receipt['imported_files']]
(OUT/'inventory.json').write_text(json.dumps(inventory,ensure_ascii=False,indent=2)+'\n',encoding='utf-8')
(OUT/'verification.json').write_text(json.dumps(result,ensure_ascii=False,indent=2)+'\n',encoding='utf-8')
print(json.dumps(result,ensure_ascii=False,indent=2))

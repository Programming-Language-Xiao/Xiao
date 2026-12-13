"""Enumerate every unresolved file; declaration keyword matches are not clearance."""
import collections
import json
import pathlib

root=pathlib.Path(__file__).resolve().parent
files=json.loads((root/'source/files.json').read_text())
rows=[]
for f in files:
    path=f['path']
    category=('license-text' if path=='LICENSE' else 'implementation' if pathlib.PurePosixPath(path).suffix in
              ['.cpp','.h','.c','.hpp'] else 'build-test-doc')
    rows.append(dict(path=path,sha256=f['sha256'],category=category,
        declaration_keyword_match=bool(f['declarations']),signed_off=False,
        missing_proof='root license licensor/coverage authority' if path=='LICENSE' else
        'author/import origin, upstream revision and retained notices; no independent per-file provenance approval',
        risk='inherited notice/license obligations may be missing; ownership not established',
        required_evidence='maintainer origin mapping + upstream comparison + independent named reviewer'))
(root/'source/unresolved-files.json').write_text(json.dumps(dict(commit='fd20aaf2f8a14097b16552c0f8d7422cbe6105f1',
    tree='c18e4bc9fc2b770f7957dbbedddb15b32c7910ed',files=rows,
    counts=dict(collections.Counter(r['category'] for r in rows)),
    note='all 282 provenance approvals pending; 275 lack keyword matches; other seven are not automatically cleared'),indent=2))
(root/'source/unresolved-files.txt').write_text('\n'.join(r['path']+'\t'+r['category']+'\t'+r['missing_proof'] for r in rows)+'\n')

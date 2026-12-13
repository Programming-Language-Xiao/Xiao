"""Gate all matrix rows and expected failures, preserve compact lossless logs."""
import gzip
import hashlib
import json
import pathlib
import sys

root=pathlib.Path(sys.argv[1]); failures=[]; summary={}
for name,expected in [('real-matrix',96),('minimal',32),('effect',32)]:
    directory=root/name
    rows=json.loads((directory/'matrix.json').read_text())
    summary[name]=dict(rows=len(rows),executed=sum(r.get('status')=='executed' for r in rows))
    if len(rows)!=expected or any(r.get('status')!='executed' or
        (r['passes'] and not r.get('repeat_equal')) for r in rows): failures.append(name)
    failure=json.loads((directory/'fail-closed.json').read_text())
    if failure['exit']==0 or failure['new_ir'] or failure['backend_invoked'] or failure['published']:
        failures.append(name+' fail-closed')
effect=json.loads((root/'effect/effectiveness.json').read_text())
if len(effect)!=32 or any(r['passes'] and (not r['backend_instructions_differ'] or
    not r['postopt_instructions_differ'] or not r['postopt_semantic_equal']) for r in effect):
    failures.append('effect instruction stream/postopt')
for path in (p for name in ['real-matrix','minimal','effect'] for p in (root/name).rglob('commands.json')):
    raw=path.read_bytes(); json.loads(raw)
    path.with_suffix('.json.gz').write_bytes(gzip.compress(raw,mtime=0)); path.unlink()
summary['failures']=failures
(root/'summary.json').write_text(json.dumps(summary,indent=2))
manifest=[dict(path=p.relative_to(root).as_posix(),bytes=p.stat().st_size,
               sha256=hashlib.file_digest(p.open('rb'),'sha256').hexdigest())
          for p in sorted(root.rglob('*')) if p.is_file() and p.name!='sha256.json']
(root/'sha256.json').write_text(json.dumps(manifest,indent=2))
if failures: raise SystemExit('probe rejected: '+str(failures))

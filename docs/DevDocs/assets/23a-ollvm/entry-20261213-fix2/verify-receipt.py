"""Final local audit: complete extension, lossless logs and small-file manifest."""
import ast
import gzip
import hashlib
import json
import pathlib

out=pathlib.Path(__file__).resolve().parent
http=out/'linux/http'
rows=json.loads((http/'matrix/matrix.json').read_text())
assert len(rows)==32 and all(r.get('status')=='executed' and
    (not r['passes'] or r.get('repeat_equal')) for r in rows)
failure=json.loads((http/'matrix/fail-closed.json').read_text())
assert failure['exit']!=0 and not any(failure[k] for k in ['new_ir','backend_invoked','published'])
events=json.loads((http/'host-events.json').read_text())
assert events['count']==161 and all(r==dict(method='GET',path='/hello') for r in events['events'])
summary=dict(rows=len(rows),executed=len(rows),golden_stdout='200\n2\nclosed\n',
    stderr='',exit=0,requests=events['count'],source_close_executed=True,
    resource_zero_measured=False,tls=False,cancellation=False)
(out/'http-summary.json').write_text(json.dumps(summary,indent=2))
for path in out.rglob('commands.json'):
    raw=path.read_bytes();json.loads(raw)
    zipped=gzip.compress(raw,mtime=0);assert gzip.decompress(zipped)==raw
    path.with_suffix('.json.gz').write_bytes(zipped);path.unlink()
for path in out.rglob('*.json.gz'): json.loads(gzip.decompress(path.read_bytes()))
for path in out.glob('*.py'): ast.parse(path.read_text(encoding='utf8'))
files=[]
for path in sorted(out.rglob('*')):
    if path.is_file() and path.name!='receipt-sha256.json':
        files.append(dict(path=path.relative_to(out).as_posix(),bytes=path.stat().st_size,
            sha256=hashlib.file_digest(path.open('rb'),'sha256').hexdigest()))
workflow=out.parents[4]/'.github/workflows/ollvm-probe.yml'
assert workflow.exists(),workflow
(out/'workflow-sha256.json').write_text(json.dumps(dict(path='.github/workflows/ollvm-probe.yml',
    sha256=hashlib.file_digest(workflow.open('rb'),'sha256').hexdigest()),indent=2))
# Include workflow binding itself after it is written.
files=[f for f in files if f['path']!='workflow-sha256.json']
p=out/'workflow-sha256.json'
files.append(dict(path=p.name,bytes=p.stat().st_size,sha256=hashlib.file_digest(p.open('rb'),'sha256').hexdigest()))
(out/'receipt-sha256.json').write_text(json.dumps(files,indent=2))
print('complete matrices, HTTP 161 requests, source/Python/log integrity verified')

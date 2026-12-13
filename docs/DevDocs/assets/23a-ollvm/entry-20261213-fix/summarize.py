"""Freeze small results; gzip raw command streams losslessly."""
import collections
import gzip
import hashlib
import json
import pathlib
import statistics

out=pathlib.Path(__file__).resolve().parent
summary={}
for platform in ['windows','linux']:
    rows=json.loads((out/platform/'matrix.json').read_text())
    perf=[]
    for r in rows:
        if r.get('status')!='executed': continue
        perf.append(dict(input=r['input'],level=r['level'],passes=r['passes'],
            object_bytes=r['object_bytes'],executable_bytes=r['executable_bytes'],
            median_run_seconds=statistics.median(r['run_seconds']),
            machine_branches=r['machine_branches'],optimized=r['optimized_counts'],
            obfuscated=r['obfuscated_counts'],postopt=r.get('postopt_counts')))
    summary[platform]=dict(rows=len(rows),status=dict(collections.Counter(r.get('status') for r in rows)),
        repeats=dict(collections.Counter(str(r.get('repeat_equal')) for r in rows if r['passes'])),
        same_objects=[dict(input=r['input'],level=r['level'],passes=r['passes']) for r in rows
                      if r['passes'] and not r.get('object_differs')],performance=perf)
(out/'summary.json').write_text(json.dumps(summary,indent=2),encoding='utf8')
for p in out.rglob('commands.json'):
    raw=p.read_bytes()
    zipped=gzip.compress(raw,mtime=0)
    p.with_suffix('.json.gz').write_bytes(zipped)
    assert gzip.decompress(zipped)==raw
    p.unlink()
artifacts=[]
for p in sorted(out.rglob('*')):
    if p.is_file() and p.name!='receipt-sha256.json':
        artifacts.append(dict(path=p.relative_to(out).as_posix(),bytes=p.stat().st_size,
            sha256=hashlib.file_digest(p.open('rb'),'sha256').hexdigest()))
(out/'receipt-sha256.json').write_text(json.dumps(artifacts,indent=2),encoding='utf8')

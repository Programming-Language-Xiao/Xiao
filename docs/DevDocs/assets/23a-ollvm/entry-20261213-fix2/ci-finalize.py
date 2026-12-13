"""Preserve failed CI diagnostics without publishing SDKs, IR or binaries."""
import gzip
import hashlib
import json
import os
import pathlib

out=pathlib.Path(os.environ['FIX2_RECEIPT']);out.mkdir(parents=True,exist_ok=True)
meta={key:os.environ.get(key) for key in ['GITHUB_REPOSITORY','GITHUB_SHA','GITHUB_REF',
    'GITHUB_RUN_ID','GITHUB_RUN_ATTEMPT','RUNNER_OS','RUNNER_ARCH','ImageOS','ImageVersion']}
meta['run_url']='https://github.com/{}/actions/runs/{}'.format(meta['GITHUB_REPOSITORY'],meta['GITHUB_RUN_ID'])
meta['status']='inspect job conclusion and summary; artifact upload is not probe success'
(out/'run.json').write_text(json.dumps(meta,indent=2))
for p in out.rglob('commands.json'):
    raw=p.read_bytes();p.with_suffix('.json.gz').write_bytes(gzip.compress(raw,mtime=0));p.unlink()
manifest=[dict(path=p.relative_to(out).as_posix(),bytes=p.stat().st_size,
    sha256=hashlib.file_digest(p.open('rb'),'sha256').hexdigest()) for p in sorted(out.rglob('*'))
    if p.is_file() and p.name!='sha256.json']
(out/'sha256.json').write_text(json.dumps(manifest,indent=2))

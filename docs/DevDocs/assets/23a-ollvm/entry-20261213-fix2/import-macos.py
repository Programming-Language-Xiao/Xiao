"""Verify downloaded receipt before importing only manifest-listed small evidence."""
import gzip
import hashlib
import json
import pathlib
import shutil

root=pathlib.Path(__file__).resolve().parent
src=pathlib.Path('D:/project/Xiao/.xiao-orchestrator/tmp/ollvm-macos')
dst=root/'macos'
manifest=json.loads((src/'sha256.json').read_text())
def sha(p): return hashlib.file_digest(p.open('rb'),'sha256').hexdigest()
for row in manifest:
    rel=pathlib.PurePosixPath(row['path'])
    assert not rel.is_absolute() and '..' not in rel.parts
    p=src.joinpath(*rel.parts)
    assert p.stat().st_size==row['bytes'] and sha(p)==row['sha256'],row['path']
    assert p.stat().st_size<10*1024*1024,row['path']
run=json.loads((src/'run.json').read_text())
assert run['GITHUB_RUN_ID']=='49102044904' and run['GITHUB_RUN_ATTEMPT']=='1'
assert run['GITHUB_SHA']=='bf493771c0c35ea03aa52b37529da60f0014ea8d'
assert run['RUNNER_ARCH']=='ARM64'
summary=json.loads((src/'summary.json').read_text());assert summary['failures']==[]
checks={}
for name,n in [('real-matrix',96),('minimal',32),('effect',32)]:
    rows=json.loads((src/name/'matrix.json').read_text())
    assert len(rows)==n and all(r.get('status')=='executed' and r['semantic_equal'] and
        (not r['passes'] or r['repeat_equal']) for r in rows)
    fail=json.loads((src/name/'fail-closed.json').read_text())
    assert fail['exit']==1 and not any(fail[k] for k in ['new_ir','backend_invoked','published'])
    json.loads(gzip.decompress((src/name/'commands.json.gz').read_bytes()))
    checks[name]=dict(rows=n,semantic_equal=n,repeat_equal=sum(bool(r.get('repeat_equal')) for r in rows),fail_closed=fail)
effect=json.loads((src/'effect/effectiveness.json').read_text())
assert len(effect)==32
assert all(not r['passes'] or all(r[k] for k in ['backend_instructions_differ',
    'postopt_instructions_differ','postopt_semantic_equal']) for r in effect)
source=json.loads((src/'source/identity.json').read_text())
assert source['commit']=='fd20aaf2f8a14097b16552c0f8d7422cbe6105f1'
assert source['tree']=='c18e4bc9fc2b770f7957dbbedddb15b32c7910ed'
assert json.loads((src/'source/files.json').read_text())==json.loads((root/'source/files.json').read_text())
for row in manifest:
    target=dst/row['path'];target.parent.mkdir(parents=True,exist_ok=True)
    shutil.copyfile(src/row['path'],target)
shutil.copyfile(src/'sha256.json',dst/'sha256.json')
record=dict(artifact_name='ollvm23-macos-arm64-49102044904-1',
    artifact_id=None,github_archive_digest=None,
    identity_limit='artifact name/job success supplied by orchestrator; no API artifact ID or original ZIP digest supplied',
    job_conclusion='success',job_conclusion_source='orchestrator report',run=run,
    original_manifest_sha256=sha(src/'sha256.json'),verified_manifest_files=len(manifest),
    verified_bytes=sum(r['bytes'] for r in manifest),checks=checks,effect_nonempty_retained=28,
    source=source,host_identity=json.loads((src/'host-identity.json').read_text()),
    not_covered=['HTTP','TLS','cancellation','close','drain','resource-zero'])
(root/'macos-validation.json').write_text(json.dumps(record,indent=2))
print('macOS manifest, run/head, 160 matrix rows, effectiveness and source inventory verified')

"""Verify real fixed-source build options and matched-manifest CLI evidence."""
import hashlib,json,pathlib
P=pathlib.Path;r=P(__file__).resolve().parent;repo=r.parents[5];checks=[]
def sha(p):return hashlib.sha256(P(p).read_bytes()).hexdigest()
for platform in ['windows','linux']:
 for p in (r/platform).glob('*-candidate.json'):
  j=json.loads(p.read_text(encoding='utf-8'));assert j.get('complete') and j['status'] in ['success','rejected'],p
  m=json.loads((p.parent/(j['case']+'.manifest.json')).read_text(encoding='utf-8'));base=json.loads((repo/'core/rust/crates/xiao-codegen-llvm/src/obfuscation'/(platform+'.json')).read_text(encoding='utf-8'));changed=[]
  for x,y in zip(base['files'],m['files']):
   if x!=y:assert x['role']==y['role']=='plugin';assert y['sha256']==j['plugin_sha256'];changed.append(x['role'])
  assert changed==['plugin'] and j['manifest_sha256']==sha(p.parent/(j['case']+'.manifest.json'))
  assert {k:v for k,v in base.items() if k!='files'}=={k:v for k,v in m.items() if k!='files'}
  rows=j['records'];assert rows[0]['exit']==0 and rows[0]['runtime_exit']==0 and rows[0]['stdout_hex']=='300a300a310a310a' and rows[0]['stderr_hex']==''
  if j['status']=='success':
   assert len(rows)==3 and rows[1]['cache_hit'] is False and rows[2]['cache_hit'] is True and rows[1]['exe_sha256']==rows[2]['exe_sha256']
   for row in rows[1:]:
    assert row['counts']['fla']>0 and row['runtime_exit']==0 and row['stdout_hex']==rows[0]['stdout_hex'] and not row['stderr_hex'];identity=json.loads((p.parent/(row['case']+'.identity.json')).read_text(encoding='utf-8'));assert j['plugin_sha256'] in json.dumps(identity['tools'])
  else:
   failed=rows[-1];assert failed['code'] in ['X11-CLI-OBF-004','X11-CLI-OBF-005','X11-CLI-OBF-006'];assert all(failed[k] for k in ['old_preserved','no_new_ir','no_success_cache'])
  checks.append(dict(platform=platform,case=j['case'],status=j['status'],matched_manifest=True,plugin_sha256=j['plugin_sha256'],core_sha256=j['core_sha256'],actual_cli=True))
eh=json.loads((r/'windows-build.json').read_text(encoding='utf-8'));entry=next(x for x in eh['records'] if x['label']=='eh-off-build');assert entry['exit']!=0;assert 'exception handling disabled' in (r/'eh-off-build.stdout.log').read_text(encoding='utf-8');assert '-fno-exceptions' in (r/'eh-off-build.ninja').read_text(encoding='utf-8')
assert '-fno-rtti' in (r/'rtti-off-build.ninja').read_text(encoding='utf-8');assert '-frtti' in (r/'linux/rtti-on-build.ninja').read_text(encoding='utf-8');assert '-U_GLIBCXX_USE_CXX11_ABI -D_GLIBCXX_USE_CXX11_ABI=0' in (r/'linux/cxxabi0-build.ninja').read_text(encoding='utf-8')
assert '-fno-rtti -U_GLIBCXX_USE_CXX11_ABI -D_GLIBCXX_USE_CXX11_ABI=0' in (r/'linux/cxxabi0-nortti-build.ninja').read_text(encoding='utf-8')
assert '_ZTIN4llvm2cl18GenericOptionValueE' in (r/'linux/rtti-on-opt.stderr.log').read_text(encoding='utf-8')
assert '_ZTVN4llvm2cl3optISsLb0ENS0_6parserISsEEEE' in (r/'linux/cxxabi0-nortti-opt.stderr.log').read_text(encoding='utf-8')
assert len(checks)>=3
(r/'audit.json').write_text(json.dumps(dict(passed=True,actual_candidates=checks,eh_off_build_failed_load_not_run=True,source_worktree_manifest_unchanged=True,r4_closed=False,release_authorized=False),indent=2)+'\n');print(json.dumps(checks))

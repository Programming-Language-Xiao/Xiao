"""Separate plugin build failures, admitted CLI outcomes and still missing load classes."""
import json,pathlib
P=pathlib.Path;r=P(__file__).resolve().parent;rows=[]
windows=r/'windows-build.json'
if windows.exists():
 j=json.loads(windows.read_text());eh=next((v for v in j['records'] if v['label']=='eh-off-build'),None)
 if eh:rows.append(dict(platform='windows',case='eh-off',status='not_run',build_status=eh['status'],build_exit=eh.get('exit'),seconds=eh.get('seconds'),reason='real -fno-exceptions ObfuscationConfig.cpp compilation rejects throw/catch; no complete plugin to admit/load',evidence='eh-off-build.stdout.log'))
for d in ['windows','linux']:
 for p in sorted((r/d).glob('*-candidate.json')):
  j=json.loads(p.read_text());rows.append(dict(platform=d,case=j['case'],status=j['status'],plugin_sha256=j['plugin_sha256'],manifest_sha256=j.get('manifest_sha256'),core_sha256=j.get('core_sha256'),core_build_seconds=j.get('core_build_seconds'),evidence=str(p.relative_to(r)).replace('\\','/'),records=j.get('records'),independent_opt=j.get('independent_opt'),note=j.get('note',j.get('reason'))))
linux=r/'linux/build-matrix.json'
if linux.exists():
 for e in json.loads(linux.read_text())['records']:
  if e['label'].endswith('-build') and e['status']=='failed':rows.append(dict(platform='linux',case=e['label'],status='not_run',build_status='failed',reason='no complete variant plugin produced',evidence='linux/'+e['label']+'.stdout.log',seconds=e.get('seconds')))
for row in rows:
 if row['case']=='cxxabi0':row['confounding']='RTTI also enabled; missing LLVM typeinfo; not isolated dual-ABI proof'
 if row['case']=='cxxabi0-nortti':row['isolation']='explicit -fno-rtti plus ABI0; missing old std::string LLVM option vtable'
out=dict(records=rows,release_authorized=False,r4_closed=False,meaning='success means real alternate binary loaded and ran, not a negative; rejected requires actual opt-stage CLI code, digest preflight not accepted; build-failed variants have load not_run')
(r/'matrix.json').write_text(json.dumps(out,indent=2)+'\n');print([(e['platform'],e['case'],e['status']) for e in rows])

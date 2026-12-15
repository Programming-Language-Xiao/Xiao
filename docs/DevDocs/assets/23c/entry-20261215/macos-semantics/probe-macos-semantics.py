"""Actual CLI O0 subset; expected refusals never count as obfuscation success."""
import argparse,collections,hashlib,importlib.util,json,os,pathlib,shutil,subprocess
P=pathlib.Path
def sha(p):return hashlib.sha256(P(p).read_bytes()).hexdigest()
def expected_code(name,passes):
 if name=='control' and 'sub' in passes:return 'X11-CLI-OBF-008'
 return None
def configurations():
 return [(name,[s for i,s in enumerate(['sub','bcf','fla']) if mask&(1<<i)]) for name in ['control','sub-iterator','arithmetic-iterator','condition-no-else'] for mask in range(8)]
def validate_rejection(row):
 assert all(row[k] for k in ['old_preserved','no_new_ir','no_success_cache'])
 assert not row['repeat'],row
 platform_budget = row.get('passes') in [['bcf','fla'],['sub','bcf','fla']] and row.get('source')!='control' and row['code']=='X11-CLI-OBF-007'
 assert (row['expected_code'] is not None and row['code']==row['expected_code']) or platform_budget,row
 allowed_stages={'X11-CLI-OBF-007':['ir-growth-or-size','pass-budget-throttled','upstream-budget-skip'],'X11-CLI-OBF-008':['zero-changed']}
 assert row['stage'] in allowed_stages[row['code']],row
def main():
 p=argparse.ArgumentParser()
 for key in ['repo','core','runtime','sdk','manifest','work','receipt','summary']:p.add_argument('--'+key,required=True)
 a=p.parse_args();repo=P(a.repo).resolve();work=P(a.work).resolve();rec=P(a.receipt).resolve();summary=P(a.summary).resolve();work.mkdir(parents=True,exist_ok=True);rec.mkdir(parents=True,exist_ok=True);summary.parent.mkdir(parents=True,exist_ok=True)
 assert not any((d/'config.xiao').exists() for d in [work,*work.parents])
 cache=work/'.xiao-cache/xiao.obfuscation.v1';assert not cache.exists(),'fresh isolated cache required'
 m=json.loads(P(a.manifest).read_text());sdk=P(a.sdk);assert sdk.is_dir()
 spec=importlib.util.spec_from_file_location('helper',repo/'docs/DevDocs/assets/23b/entry-20261213/probe-cli.py');helper=importlib.util.module_from_spec(spec);spec.loader.exec_module(helper)
 cli=[shutil.which('bun'),str(repo/'cli/ts/src/main.ts')];assert cli[0]
 env=os.environ.copy();env.update(XIAO_CORE_PATH=str(P(a.core).resolve()),XIAO_RUNTIME_LIBRARY=str(P(a.runtime).resolve()),XIAO_HOME=str(work/'home'),NO_COLOR='1',CARGO_BUILD_JOBS='2')
 for role,key in [('clang','XIAO_CLANG'),('llvm-as','XIAO_LLVM_AS'),('llc','XIAO_LLC'),('opt','XIAO_OPT')]:env[key]=next(f['path'] for f in m['files'] if f['role']==role)
 for name in ['control','sub-iterator','arithmetic-iterator','condition-no-else']:
  origin=repo/'docs/DevDocs/assets/23c'/('entry-20261215/perf/sources' if name=='condition-no-else' else 'entry-20261214/semantics/sources')/(name+'.xiao');shutil.copyfile(origin,work/origin.name);shutil.copyfile(origin,rec/origin.name)
 rows=[];goldens={}
 def save(done=False):
  summary.write_text(json.dumps(dict(scope='actual-xiao-build-cli O0; no independent opt substitute',records=rows,complete=done,expected_rejections=dict(collections.Counter(r['code'] for r in rows if r.get('status')=='rejected')),core_sha256=sha(a.core),runtime_sha256=sha(a.runtime),manifest_sha256=sha(a.manifest),release_authorized=False,macos_execution_claim='only the runner executing this script supplies host evidence'),indent=2)+'\n')
 def call(name,passes,repeat=False):
  label=name+'-O0-'+('-'.join(passes) or 'plain')+('-repeat' if repeat else '');out=work/(label+'-artifact'+('.exe' if os.name=='nt' else ''));ir=out.with_suffix('.ll');old=b'previous semantic executable';out.write_bytes(old);before=sorted(x.name for x in cache.iterdir()) if cache.exists() else []
  cmd=cli+['build',str(work/(name+'.xiao')),'-o',str(out),'-O0','--json']+['-'+s for s in passes]
  if passes:cmd+=['--obf-seed','1']
  row=dict(case=label,source=name,level=0,passes=passes,repeat=repeat,argv=cmd,status='running');rows.append(row);save()
  try:
   result=subprocess.run(cmd,cwd=work,env=env,capture_output=True,timeout=380);(rec/(label+'.stdout.log')).write_bytes(result.stdout);(rec/(label+'.stderr.log')).write_bytes(result.stderr);response=json.loads(result.stdout);error=response.get('error',{});row.update(exit=result.returncode,response=response,code=error.get('code'),stage=error.get('phase'),expected_code=expected_code(name,passes))
   if result.returncode:
    row.update(old_preserved=out.read_bytes()==old,no_new_ir=not ir.exists(),no_success_cache=before==(sorted(x.name for x in cache.iterdir()) if cache.exists() else []))
    validate_rejection(row)
    row['status']='rejected'
   else:
    assert row['expected_code'] is None,'unexpected success: review new platform behavior before accepting'
    run=subprocess.run([str(out)],capture_output=True,timeout=30);(rec/(label+'.run.stdout.log')).write_bytes(run.stdout);(rec/(label+'.run.stderr.log')).write_bytes(run.stderr);observed=(run.returncode,run.stdout,run.stderr);row.update(runtime_exit=run.returncode,stdout_hex=run.stdout.hex(),stderr_hex=run.stderr.hex(),exe_sha256=sha(out))
    if not passes:
     expected={'control':b'0\n0\n1\n1\n','sub-iterator':b'1\n','arithmetic-iterator':b'13\n','condition-no-else':b'1\n'}[name];assert observed==(0,expected,b'');goldens[name]=observed
    else:
     assert not ir.exists(),'successful obfuscation must not publish auxiliary IR'
     row['semantic_equal']=observed==goldens[name];assert row['semantic_equal'];identity=helper.embedded(out);(rec/(label+'.identity.json')).write_text(json.dumps(identity,indent=2)+'\n');assert identity['config']['passes']==passes and identity['config']['seed']=='1'
     assert identity['budget_policy']=='23c-128x-64MiB-300s-1GiB-v1' and identity['tools']['budget']==identity['budget_policy']
     row['counts']={e['pass']:sum(f['transformations'] for f in e['functions']) for e in identity['report']['passes']};assert all(row['counts'][s]>0 for s in passes)
     if name in ['sub-iterator','arithmetic-iterator'] and 'sub' in passes:assert row['counts']['sub']==1
     row['cache_hit']=json.loads(response['value']['value'])['cache_hit'];assert row['cache_hit']==repeat
    row['status']='success'
   save();return row
  except BaseException as e:row.update(status='failed',error=repr(e));save();raise
 save()
 for name,passes in configurations():
  first=call(name,passes)
  if passes and first['status']=='success':
   repeated=call(name,passes,True);assert repeated['exe_sha256']==first['exe_sha256']
 save(True)
if __name__=='__main__':main()

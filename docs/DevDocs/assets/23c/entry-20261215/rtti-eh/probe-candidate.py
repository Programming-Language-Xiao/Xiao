"""Matched-manifest candidate core and actual CLI, retaining load success or failure."""
import argparse,hashlib,io,json,os,pathlib,shutil,subprocess,tarfile,time
P=pathlib.Path
def sha(p):return hashlib.sha256(P(p).read_bytes()).hexdigest()
def main():
 p=argparse.ArgumentParser()
 for k in ['repo','plugin','label','snapshot','target','work','receipt','runtime','sdk','manifest']:p.add_argument('--'+k,required=True)
 a=p.parse_args();repo=P(a.repo).resolve();rec=P(a.receipt);rec.mkdir(parents=True,exist_ok=True);snap=P(a.snapshot);work=P(a.work);work.mkdir(parents=True,exist_ok=True);ext='.exe' if os.name=='nt' else '';status=dict(case=a.label,plugin=str(P(a.plugin).resolve()),plugin_sha256=sha(a.plugin),manifest_original_sha256=sha(a.manifest),status='running',release_authorized=False)
 def save(): (rec/(a.label+'-candidate.json')).write_text(json.dumps(status,indent=2)+'\n')
 save()
 if not snap.exists():
  snap.mkdir(parents=True);raw=subprocess.check_output(['git','-C',str(repo),'archive','HEAD','core/rust']);
  with tarfile.open(fileobj=io.BytesIO(raw)) as archive:archive.extractall(snap,filter='data')
  (rec/'snapshot.json').write_text(json.dumps(dict(head=subprocess.check_output(['git','-C',str(repo),'rev-parse','HEAD'],text=True).strip(),scope='git archive HEAD core/rust; only isolated manifest plugin path/digest changed',archive_sha256=hashlib.sha256(raw).hexdigest()),indent=2)+'\n')
 m=json.loads(P(a.manifest).read_text());plugin=P(a.plugin).resolve()
 for f in m['files']:
  if f['role']=='plugin':f.update(path=str(plugin),sha256=sha(plugin))
 mf=snap/'core/rust/crates/xiao-codegen-llvm/src/obfuscation'/P(a.manifest).name;mf.write_text(json.dumps(m,indent=2)+'\n');frozen=rec/(a.label+'.manifest.json');shutil.copyfile(mf,frozen);status['manifest_sha256']=sha(frozen);save()
 env=os.environ.copy();env.update(CARGO_BUILD_JOBS='2',CARGO_PROFILE_DEV_OPT_LEVEL='1',CARGO_TARGET_DIR=str(P(a.target).resolve()))
 cmd=['cargo','build','--locked','--offline','--manifest-path',str(snap/'core/rust/Cargo.toml'),'-p','xiao-driver','--bin','xiao-core','-j','2'];status['core_build_argv']=cmd;start=time.monotonic()
 with (rec/(a.label+'-core-build.stdout.log')).open('wb') as stdout,(rec/(a.label+'-core-build.stderr.log')).open('wb') as stderr:
  proc=subprocess.Popen(cmd,env=env,stdout=stdout,stderr=stderr)
  try:code=proc.wait(timeout=1200)
  except subprocess.TimeoutExpired:
   if os.name=='nt':subprocess.run(['taskkill','/PID',str(proc.pid),'/T','/F'],capture_output=True)
   else:proc.kill()
   code=proc.wait();status['core_build_timed_out']=True
 status.update(core_build_exit=code,core_build_seconds=time.monotonic()-start);save()
 if code:status.update(status='not_run',reason='matched core build did not finish successfully');save();return
 core=work/(a.label+'-core'+ext);shutil.copyfile(P(a.target)/'debug'/('xiao-core'+ext),core);core.chmod(0o755);status['core_sha256']=sha(core);save()
 env.update(XIAO_CORE_PATH=str(core.resolve()),XIAO_RUNTIME_LIBRARY=str(P(a.runtime).resolve()),XIAO_HOME=str(work/'home'),NO_COLOR='1')
 for role,key in [('clang','XIAO_CLANG'),('llvm-as','XIAO_LLVM_AS'),('llc','XIAO_LLC'),('opt','XIAO_OPT')]:env[key]=next(f['path'] for f in m['files'] if f['role']==role)
 source=work/'control.xiao';source.write_text('def choose(bool flag) -> int\n    if flag\n        return 1\n    return 0\n\nvalue = 0\nwhile value < 4\n    print(choose(value > 1))\n    value = value + 1\n');cli=[shutil.which('bun'),str(repo/'cli/ts/src/main.ts')];assert cli[0];records=[];golden=None
 import importlib.util
 spec=importlib.util.spec_from_file_location('helper',repo/'docs/DevDocs/assets/23b/entry-20261213/probe-cli.py');helper=importlib.util.module_from_spec(spec);spec.loader.exec_module(helper)
 for variant,passes in [('plain',[]),('initial',['fla']),('repeat',['fla'])]:
  label=a.label+'-'+variant;out=work/(label+'.exe');old=b'previous candidate EXE';out.write_bytes(old);ir=out.with_suffix('.ll');cache=work/'.xiao-cache/xiao.obfuscation.v1';before=sorted(p.name for p in cache.iterdir()) if cache.exists() else [];cmd=cli+['build',str(source),'-o',str(out),'-O0','--json']+['-'+p for p in passes]
  if passes:cmd+=['--obf-seed','1']
  result=subprocess.run(cmd,cwd=work,env=env,capture_output=True,timeout=380);(rec/(label+'.stdout.log')).write_bytes(result.stdout);(rec/(label+'.stderr.log')).write_bytes(result.stderr);response=json.loads(result.stdout);row=dict(case=label,argv=cmd,exit=result.returncode,response=response,code=response.get('error',{}).get('code'),stage=response.get('error',{}).get('phase'));records.append(row);status['records']=records;save()
  if result.returncode:
   row.update(old_preserved=out.read_bytes()==old,no_new_ir=not ir.exists(),no_success_cache=before==(sorted(p.name for p in cache.iterdir()) if cache.exists() else []));assert all(row[k] for k in ['old_preserved','no_new_ir','no_success_cache']);status['status']='rejected' if passes and row['code'] in ['X11-CLI-OBF-004','X11-CLI-OBF-005','X11-CLI-OBF-006'] else 'failed';status['note']='actual CLI result; only004/005 after matched digest can support opt stage admission, digest003 never treated as load proof';save();break
  run=subprocess.run([str(out)],capture_output=True,timeout=30);(rec/(label+'.run.stdout.log')).write_bytes(run.stdout);(rec/(label+'.run.stderr.log')).write_bytes(run.stderr);value=(run.returncode,run.stdout,run.stderr);assert value==(0,b'0\n0\n1\n1\n',b'');row.update(runtime_exit=run.returncode,stdout_hex=run.stdout.hex(),stderr_hex=run.stderr.hex(),exe_sha256=sha(out))
  if not passes:golden=value
  else:
   assert value==golden;identity=helper.embedded(out);(rec/(label+'.identity.json')).write_text(json.dumps(identity,indent=2)+'\n');assert sha(plugin) in json.dumps(identity['tools']);row['counts']={p['pass']:sum(f['transformations'] for f in p['functions']) for p in identity['report']['passes']};assert row['counts']['fla']>0;row['cache_hit']=json.loads(response['value']['value'])['cache_hit'];assert row['cache_hit']==(variant=='repeat')
   if variant=='repeat':assert row['exe_sha256']==records[-2]['exe_sha256'];status['status']='success';status['note']='genuine alternate configuration admitted and loaded successfully; not a loader negative'
  save()
 # Independent opt probe retains raw dynamic-loader diagnostics (never CLI substitute).
 input=work/'load-test.ll';input.write_text('define i32 @main() { ret i32 0 }\n');opt=next(f['path'] for f in m['files'] if f['role']=='opt');cmd=[opt,'-load-pass-plugin='+str(plugin),'-passes=verify','-disable-output',str(input)];r=subprocess.run(cmd,capture_output=True,timeout=60);(rec/(a.label+'-opt.stdout.log')).write_bytes(r.stdout);(rec/(a.label+'-opt.stderr.log')).write_bytes(r.stderr);status['independent_opt']=dict(argv=cmd,exit=r.returncode,scope='loader diagnostic only, not obfuscation effectiveness');status['complete']=True;save();print(a.label,status['status'],flush=True)
if __name__=='__main__':main()

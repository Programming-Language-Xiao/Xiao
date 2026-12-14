"""23C-2A actual CLI matrix. Serial, resumable, unchanged product budgets.

Internal staging snapshots are best-effort observations, not published auxiliary IR.
Only CLI success plus runtime equality and counted embedded identity is success.
"""
import argparse,gzip,hashlib,importlib.util,json,os,pathlib,re,shutil,subprocess,threading,time
P=pathlib.Path
def digest(data):return hashlib.sha256(data).hexdigest()
def sha(path):return digest(P(path).read_bytes())
def write(path,value):P(path).write_text(json.dumps(value,indent=2)+'\n',encoding='utf-8')
def main():
 p=argparse.ArgumentParser()
 for key in ['repo','core','runtime','sdk','manifest','work','receipt']:p.add_argument('--'+key,required=True)
 p.add_argument('--sources',default='control,denied,error,arithmetic,method')
 p.add_argument('--levels',default='0,1,2,3');p.add_argument('--masks',default='0,1,2,3,4,5,6,7');p.add_argument('--resume',action='store_true')
 a=p.parse_args();repo=P(a.repo).resolve();work=P(a.work).resolve();rec=P(a.receipt).resolve();work.mkdir(parents=True,exist_ok=True);rec.mkdir(parents=True,exist_ok=True)
 assert not any((root/'config.xiao').exists() for root in [work,*work.parents])
 manifest=json.loads(P(a.manifest).read_text(encoding='utf-8'));sdk=P(a.sdk);ext='.exe' if os.name=='nt' else '';cache=work/'.xiao-cache/xiao.obfuscation.v1'
 summary=rec/'summary.json';previous=json.loads(summary.read_text(encoding='utf-8')) if a.resume and summary.exists() else None
 assert previous or not cache.exists(),'fresh cache required without --resume'
 core_sha=sha(a.core);runtime_sha=sha(a.runtime);manifest_sha=sha(a.manifest)
 if previous:assert (previous['core_sha256'],previous['runtime_sha256'],previous['manifest_sha256'])==(core_sha,runtime_sha,manifest_sha)
 shutil.copyfile(a.manifest,rec/'compiled-manifest.json')
 spec=importlib.util.spec_from_file_location('helper',repo/'docs/DevDocs/assets/23b/entry-20261213/probe-cli.py');helper=importlib.util.module_from_spec(spec);spec.loader.exec_module(helper)
 env=os.environ.copy();env.update(XIAO_CORE_PATH=str(P(a.core).resolve()),XIAO_RUNTIME_LIBRARY=str(P(a.runtime).resolve()),XIAO_HOME=str(work/'home'),NO_COLOR='1',CARGO_BUILD_JOBS='2')
 for role,key in [('clang','XIAO_CLANG'),('llvm-as','XIAO_LLVM_AS'),('llc','XIAO_LLC'),('opt','XIAO_OPT')]:env[key]=next(f['path'] for f in manifest['files'] if f['role']==role)
 cli=[shutil.which('bun'),str(repo/'cli/ts/src/main.ts')];assert cli[0]
 names=a.sources.split(',');levels=list(map(int,a.levels.split(',')));masks=list(map(int,a.masks.split(',')))
 (rec/'sources').mkdir(exist_ok=True)
 for name in names:
  source=P(__file__).parent/'sources'/(name+'.xiao');shutil.copyfile(source,work/source.name);shutil.copyfile(source,rec/'sources'/source.name)
 rows=previous['records'] if previous else [];goldens={};finished={r['case']:r for r in rows if r.get('finished')}
 for r in rows:
  if r.get('finished') and r.get('status')=='success' and not r['passes']:goldens[(r['source'],r['level'])]=(r['runtime_exit'],r['stdout_hex'],r['stderr_hex'])
 def save(complete=False):
  write(summary,dict(scope='actual-xiao-build-cli; staging snapshots are diagnostic only',core=str(P(a.core).resolve()),core_sha256=core_sha,runtime_sha256=runtime_sha,manifest_sha256=manifest_sha,selected_sources=names,levels=levels,masks=masks,records=rows,complete=complete,release_authorized=False,r4_closed=False))
 def call(name,level,passes,repeat=False):
  label=f'{name}-O{level}-'+('-'.join(passes) or 'plain')+('-repeat' if repeat else '')
  if label in finished:return finished[label]
  case=rec/label;case.mkdir(exist_ok=True);out=work/(label+'.exe');ir=out.with_suffix('.ll');old=b'23C-2A previous executable';out.write_bytes(old)
  before=sorted(p.name for p in cache.iterdir()) if cache.exists() else [];cmd=cli+['build',str(work/(name+'.xiao')),'-o',str(out),f'-O{level}','--json']
  if passes:cmd+=['-'+s for s in passes]+['--obf-seed','1']
  else:cmd+=['--emit-llvm',str(ir)]
  row=dict(case=label,source=name,level=level,passes=passes,repeat=repeat,argv=cmd,status='running',finished=False);rows.append(row);save()
  stop=threading.Event();observed={};snapshot_errors=[]
  def watch():
   seen={}
   while not stop.is_set():
    for stage in work.glob('.xiao-obf-*'):
     try:paths=list(stage.iterdir())
     except OSError:continue
     for path in paths:
      if path.name not in ['input.ll','optimized.ll','obfuscated.ll','report.json'] and not (path.name.startswith('xiao-obfuscated-') and path.suffix=='.o'):continue
      try:
       stat=path.stat();signature=(stat.st_size,stat.st_mtime_ns)
       if seen.get(path)==signature or stat.st_size>64*1024*1024:continue
       data=path.read_bytes();seen[path]=signature
       if data:observed[path.name if path.suffix!='.o' else 'backend.o']=data
      except OSError:pass
    stop.wait(.02)
  thread=threading.Thread(target=watch,daemon=True);thread.start();start=time.monotonic()
  try:
   result=subprocess.run(cmd,cwd=work,env=env,capture_output=True,timeout=380)
   (case/'cli.stdout.log').write_bytes(result.stdout);(case/'cli.stderr.log').write_bytes(result.stderr)
   parsed=json.loads(result.stdout);error=parsed.get('error',{});row.update(exit=result.returncode,code=error.get('code'),stage=error.get('phase'),response=parsed,seconds=time.monotonic()-start)
   if result.returncode:
    row.update(old_preserved=out.read_bytes()==old,no_new_ir=not ir.exists(),no_new_success_cache=(sorted(p.name for p in cache.iterdir()) if cache.exists() else [])==before)
    assert row['old_preserved'] and row['no_new_ir'] and row['no_new_success_cache'],'failure publication protection'
    row['status']='rejected' if row['code'] in ['X11-CLI-OBF-007','X11-CLI-OBF-008'] else 'failed'
   else:
    run=subprocess.run([str(out)],capture_output=True,timeout=30);(case/'run.stdout.log').write_bytes(run.stdout);(case/'run.stderr.log').write_bytes(run.stderr)
    value=(run.returncode,run.stdout.hex(),run.stderr.hex());row.update(runtime_exit=run.returncode,stdout_hex=run.stdout.hex(),stderr_hex=run.stderr.hex(),exe_sha256=sha(out),exe_bytes=out.stat().st_size)
    if not passes:
     assert run.returncode==(3 if name in ['denied','error'] else 0),value
     if name=='control':assert run.stdout==b'0\n0\n1\n1\n' and not run.stderr
     if name=='denied':assert b'X06-RUNTIME-026' in run.stderr and not run.stdout
     if name=='error':assert b'X06-RUNTIME-013' in run.stderr and not run.stdout
     if name in ['arithmetic','arithmetic-iterator']:assert run.stdout==b'13\n' and not run.stderr
     if name=='method':assert run.stdout==b'2\n7\n' and not run.stderr
     if name=='sub-iterator':assert run.stdout==b'1\n' and not run.stderr
     assert (name,0) not in goldens or value==goldens[(name,0)],'plain cross-O semantics'
     goldens[(name,level)]=value
     if ir.exists():shutil.copyfile(ir,case/'plain.ll');ir.unlink()
    else:
     row['semantic_equal']=value==goldens[(name,level)];assert row['semantic_equal'],'semantic mismatch'
     identity=helper.embedded(out);write(case/'identity.json',identity);row['identity_readback']=True
     assert identity['config']['passes']==passes
     public=json.loads(parsed['value']['value']);row['cache_hit']=public['cache_hit'];assert row['cache_hit']==repeat,'unexpected cache state'
     row['effectiveness']=identity['report'];counts={e['pass']:sum(f['transformations'] for f in e['functions']) for e in identity['report']['passes']};row['counts']=counts;assert all(counts[s]>0 for s in passes)
    row['status']='success'
  except Exception as error:row.update(status='failed',error=repr(error),seconds=time.monotonic()-start)
  finally:
   stop.set();thread.join(timeout=2)
   snapshots={}
   for filename,data in observed.items():
    snapshots[filename]=dict(bytes=len(data),sha256=digest(data),note='last observed internal staging bytes; may race writer; not a published CLI IR')
    with gzip.open(case/(filename+'.gz'),'wb') as f:f.write(data)
    if filename=='report.json':
     try:row['observed_report']=json.loads(data)
     except ValueError:pass
   row['staging_snapshots']=snapshots
   if 'input.ll' in snapshots and 'obfuscated.ll' in snapshots:row['observed_ir_growth']=snapshots['obfuscated.ll']['bytes']/snapshots['input.ll']['bytes']
   objdump=sdk/'bin'/('llvm-objdump'+ext)
   if objdump.is_file() and (not repeat) and (name in ['arithmetic','arithmetic-iterator','sub-minimal','sub-iterator']) and level==0 and row.get('exit')==0:
    target=out
    if 'backend.o' in observed:target=work/'diagnostic-backend.o';target.write_bytes(observed['backend.o'])
    try:
     dump=subprocess.run([str(objdump),'--disassemble',str(target)],capture_output=True,timeout=60)
     row['machine_code']=dict(tool=str(objdump),scope='captured backend object' if target!=out else 'linked executable (includes Runtime/identity differences)',exit=dump.returncode,bytes=len(dump.stdout),sha256=digest(dump.stdout))
     with gzip.open(case/'disassembly.log.gz','wb') as f:f.write(dump.stdout)
    except Exception as error:row['machine_code_error']=repr(error)
    if target!=out:target.unlink(missing_ok=True)
   row['finished']=True;write(case/'record.json',row);save();finished[label]=row
   print(label+': '+row['status']+' '+str(row.get('code'))+' '+str(row.get('counts','')),flush=True)
  return row
 save()
 for name in names:
  for level in levels:
   if 0 not in masks:call(name,level,[])
   for mask in masks:
    passes=[s for i,s in enumerate(['sub','bcf','fla']) if mask&(1<<i)]
    initial=call(name,level,passes)
    if passes and initial['status']=='success':
     repeated=call(name,level,passes,True)
     assert repeated.get('exe_sha256')==initial['exe_sha256'] and repeated['status']=='success'
 save(True)
if __name__=='__main__':main()

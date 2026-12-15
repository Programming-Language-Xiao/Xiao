"""Bounded actual CLI search for adversarial/deep CFG and product over-limit refusal."""
import argparse,gzip,hashlib,importlib.util,json,os,pathlib,re,shutil,subprocess,sys,threading,time
P=pathlib.Path
def write(path,value):P(path).write_text(json.dumps(value,indent=2)+'\n',encoding='utf-8')
if os.name=='nt':
 sys.path.insert(0,'D:/Temp/23c-evidence-tools');import psutil
def digest(b):return hashlib.sha256(b).hexdigest()
def main():
 p=argparse.ArgumentParser()
 for k in ['repo','core','runtime','sdk','manifest','work','receipt']:p.add_argument('--'+k,required=True)
 a=p.parse_args();repo=P(a.repo).resolve();work=P(a.work).resolve();rec=P(a.receipt).resolve();sdk=P(a.sdk);work.mkdir(parents=True,exist_ok=True);rec.mkdir(parents=True,exist_ok=True);m=json.loads(P(a.manifest).read_text())
 env=os.environ.copy();env.update(XIAO_CORE_PATH=str(P(a.core).resolve()),XIAO_RUNTIME_LIBRARY=str(P(a.runtime).resolve()),XIAO_HOME=str(work/'home'),NO_COLOR='1',CARGO_BUILD_JOBS='2')
 for role,key in [('clang','XIAO_CLANG'),('llvm-as','XIAO_LLVM_AS'),('llc','XIAO_LLC'),('opt','XIAO_OPT')]:env[key]=next(f['path'] for f in m['files'] if f['role']==role)
 cli=[shutil.which('bun'),str(repo/'cli/ts/src/main.ts')];assert cli[0]
 spec=importlib.util.spec_from_file_location('helper',repo/'docs/DevDocs/assets/23b/entry-20261213/probe-cli.py');helper=importlib.util.module_from_spec(spec);spec.loader.exec_module(helper)
 cases=[];expected=json.loads((rec/'generated-sources.json').read_text())
 for item in expected:
  source=rec/'sources'/(item['case']+'.xiao');case=rec/item['case'];case.mkdir(exist_ok=True);shutil.copyfile(source,case/source.name);cwd=work/item['case'];cwd.mkdir(exist_ok=True);src=cwd/source.name;shutil.copyfile(source,src);(case/'source.xiao').write_bytes(source.read_bytes())
  rows=[];plain=None
  for label,passes in [('plain',[]),('triple',['sub','bcf','fla'])]:
   out=cwd/(label+'-artifact.exe');old=b'23C-3B old executable';out.write_bytes(old);ir=out.with_suffix('.ll');cache=cwd/'.xiao-cache';assert not cache.exists();cmd=cli+['build',str(src),'-o',str(out),'-O0','--json']+['-'+x for x in passes]
   if not passes:cmd+=['--emit-llvm',str(ir)]
   if passes:cmd+=['--obf-seed','1']
   started=time.perf_counter();p=subprocess.Popen(cmd,cwd=cwd,env=env,stdout=subprocess.PIPE,stderr=subprocess.PIPE);samples=[];observed={};stop=threading.Event();known=set()
   def monitor():
    while not stop.is_set():
     try:
      if os.name=='nt':
       ps=[psutil.Process(p.pid),*psutil.Process(p.pid).children(recursive=True)];entries=[dict(pid=q.pid,rss=q.memory_info().rss,name=q.name()) for q in ps if q.is_running()]
      else:
       entries=[]
       for d in P('/proc').iterdir():
        if not d.name.isdigit():continue
        try:
         s=(d/'stat').read_text();i=s.rfind(')');v=s[i+2:].split();rss=int(v[21])*os.sysconf('SC_PAGE_SIZE')
         if int(d.name)==p.pid or int(v[1]) in known:entries.append(dict(pid=int(d.name),rss=rss,name=s[s.find('(')+1:i]))
        except (OSError,ValueError,IndexError):pass
       known.update(x['pid'] for x in entries)
      samples.append(dict(seconds=time.perf_counter()-started,processes=entries,tree_rss=sum(x['rss'] for x in entries)))
      for d in cwd.glob('.xiao-obf-*'):
       try:files=list(d.iterdir())
       except OSError:continue
       for f in files:
        if f.name not in ['input.ll','optimized.ll','obfuscated.ll','embedded.ll','report.json']:continue
        try:
         if f.stat().st_size>64*1024*1024:continue
         b=f.read_bytes()
         if b:observed[f.name]=b
        except OSError:pass
     except Exception:pass
     stop.wait(.02)
   t=threading.Thread(target=monitor,daemon=True);t.start()
   try:stdout,stderr=p.communicate(timeout=250)
   except subprocess.TimeoutExpired:p.kill();stdout,stderr=p.communicate();
   stop.set();t.join(timeout=2);elapsed=time.perf_counter()-started;(case/(label+'.stdout.log')).write_bytes(stdout);(case/(label+'.stderr.log')).write_bytes(stderr)
   row=dict(case=label,argv=cmd,exit=p.returncode,seconds=elapsed,source_bytes=source.stat().st_size,sampled_tree_peak_rss=max((x['tree_rss'] for x in samples),default=0),sample_count=len(samples),max_poll_interval=max((b['seconds']-a['seconds'] for a,b in zip(samples,samples[1:])),default=None),status='running')
   with gzip.open(case/(label+'-rss.jsonl.gz'),'wt') as f:
    for x in samples:f.write(json.dumps(x)+'\n')
   try:response=json.loads(stdout);error=response.get('error',{});row.update(response=response,code=error.get('code'),stage=error.get('phase'))
   except ValueError:row.update(code=None,stage=None,response=None)
   if label=='plain':
    if p.returncode==0:
     run=subprocess.run([str(out)],capture_output=True,timeout=30);plain=(run.returncode,run.stdout,run.stderr);row.update(runtime_exit=run.returncode,stdout_hex=run.stdout.hex(),stderr_hex=run.stderr.hex(),exe_bytes=out.stat().st_size,exe_sha256=digest(out.read_bytes()));(case/'plain.run.stdout.log').write_bytes(run.stdout);(case/'plain.run.stderr.log').write_bytes(run.stderr);assert run.returncode==0;shutil.copyfile(ir,case/'plain.ll')
    else:row['status']='failed';rows.append(row);break
   elif p.returncode:
    row.update(old_preserved=out.read_bytes()==old,no_new_ir=not ir.exists(),no_success_cache=not any(cwd.glob('.xiao-cache/**/success.json')));assert all(row[x] for x in ['old_preserved','no_new_ir','no_success_cache'])
    row['status']='rejected'
   else:
    run=subprocess.run([str(out)],capture_output=True,timeout=30);observed_run=(run.returncode,run.stdout,run.stderr);identity=helper.embedded(out);row.update(status='success',runtime_exit=run.returncode,stdout_hex=run.stdout.hex(),stderr_hex=run.stderr.hex(),exe_bytes=out.stat().st_size,exe_sha256=digest(out.read_bytes()),semantic_equal=observed_run==plain,counts={e['pass']:sum(f['transformations'] for f in e['functions']) for e in identity['report']['passes']});identity_path=case/(label+'.identity.json');identity_path.write_text(json.dumps(identity,indent=2)+'\n');assert row['semantic_equal'] and all(x>0 for x in row['counts'].values())
   if 'input.ll' in observed and 'obfuscated.ll' in observed:
    obj=observed['obfuscated.ll'];obj=b'\n'.join(line for line in obj.splitlines() if not line.startswith(b'; ModuleID =') and not line.startswith(b'source_filename ='))+b'\n';plainir=P((case.parent/'plain.ll') if (case.parent/'plain.ll').exists() else case/'plain.ll').read_bytes();main=[];inside=False
    for line in plainir.splitlines():
     if line.startswith(b'define ') and b' @main(' in line:inside=True
     if inside:main.append(line)
     if inside and line==b'}':inside=False
    startup=b'\n'.join(main)+b'\n' if main else b'';final=obj+startup
    row['ir']={'input_bytes':len(observed['input.ll']),'optimized_bytes':len(observed.get('optimized.ll',b'')),'final_bytes':len(final),'growth_observed':len(final)/len(observed['input.ll']),'growth_without_startup':len(obj)/len(observed['input.ll']),'sha256':{k:digest(v) for k,v in observed.items()}}
    for k,v in observed.items():
     with gzip.open(case/(k+'.gz'),'wb') as f:f.write(v)
   if label=='triple' and row.get('status')=='rejected':assert row['code']=='X11-CLI-OBF-007' and row['stage'] in ['ir-growth-or-size','pass-budget-throttled','upstream-budget-skip'],row
   rows.append(row)
   for f in [out,*cwd.glob('.xiao-cache/**/artifact'),*cwd.glob('.xiao-cache/**/artifact.map')]:
    if f.is_file():f.unlink()
   if p.returncode and label=='triple':break
  write(case/'summary.json',dict(source=item,records=rows,complete=len(rows)==2,expected_code='X11-CLI-OBF-007' if len(rows)>1 and rows[1].get('status')=='rejected' else None))
  cases.append(dict(case=item,records=rows))
  (rec/'progress.json').write_text(json.dumps(cases,indent=2)+'\n')
 (rec/'summary.json').write_text(json.dumps(dict(records=cases,complete=len(cases)==len(expected),release_authorized=False),indent=2)+'\n');print([(x['case']['case'],[(q['case'],q['status'],q.get('code'),q.get('ir',{}).get('growth_observed')) for q in x['records']]) for x in cases])
if __name__=='__main__':main()


"""30 actual CLI cold builds. Darwin time calibration and independent ps sampling."""
import argparse,collections,gzip,hashlib,importlib.util,json,os,pathlib,re,signal,statistics,subprocess,sys,threading,time
P=pathlib.Path
POLICY='23c-128x-64MiB-300s-1GiB-v1'
def sha(b):return hashlib.sha256(b).hexdigest()
def write(p,j):
 p=P(p);tmp=p.with_suffix(p.suffix+'.tmp');tmp.write_text(json.dumps(j,indent=2)+'\n',encoding='utf-8');tmp.replace(p)
def parse_ps(text):
 rows=[]
 for line in text.splitlines():
  fields=line.strip().split(None,8)
  if len(fields)<9:continue
  try:pid,ppid,rss=map(int,fields[:3])
  except ValueError:continue
  rows.append(dict(pid=pid,ppid=ppid,rss_bytes=rss*1024,start_time=' '.join(fields[3:8]),command=fields[8]))
 return rows
def descendants(rows,root,tracked):
 selected={(root_pid,start) for root_pid,start in tracked if any(r['pid']==root_pid and r['start_time']==start for r in rows)}
 for r in rows:
  if r['pid']==root and (not any(pid==root for pid,_ in tracked) or (root,r['start_time']) in tracked):selected.add((r['pid'],r['start_time']))
 for _ in range(32):
  parents={pid for pid,_ in selected};new={(r['pid'],r['start_time']) for r in rows if r['ppid'] in parents}
  if new<=selected:break
  selected|=new
 tracked.update(selected)
 return [r for r in rows if (r['pid'],r['start_time']) in selected]
def sample_ps():
 r=subprocess.run(['/bin/ps','-axo','pid=,ppid=,rss=,lstart=,comm='],capture_output=True,text=True,timeout=5)
 if r.returncode:raise RuntimeError(r.stderr)
 return parse_ps(r.stdout)
def parse_time(text):
 fields={}
 for line in text.splitlines():
  m=re.match(r'\s*([0-9.]+)\s+real\s+([0-9.]+)\s+user\s+([0-9.]+)\s+sys',line)
  if m:fields.update(real_seconds=float(m[1]),user_seconds=float(m[2]),sys_seconds=float(m[3]));continue
  m=re.match(r'\s*(\d+)\s+(.+?)\s*$',line)
  if m:fields[m[2]]=int(m[1])
 return fields
def unit_scale(low,high,allocated):
 delta=high-low;scales=[s for s in [1,1024] if .65*allocated<=delta*s<=1.5*allocated]
 assert len(scales)==1,('ambiguous time RSS calibration',low,high,allocated,scales)
 return scales[0]
def canonical(data):return ('\n'.join('source_filename = "xiao-obfuscation"' if l.startswith('source_filename =') else l for l in data.decode().splitlines() if not l.startswith('; ModuleID ='))+'\n').encode()
def main():
 p=argparse.ArgumentParser();p.add_argument('--self-check',action='store_true');p.add_argument('--self-check-output')
 for k in ['repo','core','runtime','sdk','manifest','work','receipt','summary']:p.add_argument('--'+k)
 a=p.parse_args()
 if a.self_check:
  fixture='10 1 12 Tue Dec 15 10:00:00 2026 bun\n11 10 8 Tue Dec 15 10:00:01 2026 opt\n12 1 99 Tue Dec 15 10:00:02 2026 other'
  rows=parse_ps(fixture);tracked=set();assert [r['pid'] for r in descendants(rows,10,tracked)]==[10,11];assert sum(r['rss_bytes'] for r in descendants(rows,10,tracked))==20*1024
  reused=[dict(rows[1],start_time='new',ppid=1)];assert not descendants(reused,999,tracked)
  assert parse_time(' 1.25 real 0.40 user 0.10 sys\n 123 maximum resident set size')['real_seconds']==1.25
  assert unit_scale(1000,1000+64*1024*1024,64*1024*1024)==1 and unit_scale(1000,1000+65536,64*1024*1024)==1024
  ambiguous=False
  try:unit_scale(10,10,64*1024*1024)
  except AssertionError:ambiguous=True
  assert ambiguous
  live=dict(status='not_run_windows')
  if os.name!='nt':
   child=subprocess.Popen([sys.executable,'-c','import time; time.sleep(2)'])
   try:
    observed=descendants(sample_ps(),child.pid,set());assert any(r['pid']==child.pid and r['rss_bytes']>0 for r in observed);live=dict(status='pass',processes=observed)
   finally:child.terminate();child.wait()
  result=dict(self_check=True,parse_ps=True,start_identity_pid_reuse=True,time_parser=True,unit_inference=True,ambiguous_calibration_rejected=True,live_sampling=live,host=sys.platform,macos_execution=False)
  if a.self_check_output:write(a.self_check_output,result)
  print(json.dumps(result));return
 for k in ['repo','core','runtime','sdk','manifest','work','receipt','summary']:assert getattr(a,k),'missing --'+k
 repo=P(a.repo).resolve();work=P(a.work).resolve();rec=P(a.receipt).resolve();summary=P(a.summary).resolve();rec.mkdir(parents=True,exist_ok=True);summary.parent.mkdir(parents=True,exist_ok=True);rows=[];goldens={};calibration={};host=dict(platform=sys.platform,uname=list(os.uname()) if hasattr(os,'uname') else [],python=sys.version)
 material={key:dict(path=str(P(getattr(a,key)).resolve()),sha256=sha(P(getattr(a,key)).read_bytes())) for key in ['core','runtime','manifest']}
 def save(done=False):
  groups=collections.defaultdict(list)
  for r in rows:
   if r.get('finished'):groups[(r['source'],tuple(r['passes']))].append(r)
  stats=[]
  for (name,passes),items in groups.items():
   cell=dict(source=name,passes=passes,statuses=dict(collections.Counter(r['status'] for r in items)))
   for key in ['wall_seconds','exe_bytes','object_bytes','sampled_tree_peak_rss','time_maxresident_bytes']:
    values=[r[key] for r in items if r.get(key) is not None]
    cell[key]=dict(n=len(values),min=min(values),median=statistics.median(values),max=max(values)) if values else None
   for key in ['final_bytes','growth']:
    values=[r['ir'][key] for r in items if 'ir' in r];cell[key]=dict(n=len(values),min=min(values),median=statistics.median(values),max=max(values)) if values else None
   stats.append(cell)
  write(summary,dict(records=rows,complete=done,host=host,materials=material,calibration=calibration,statistics=stats,expected_builds=30,method='Darwin time -l and independent ps RSS KiB->bytes polling, requested50ms; plugin shares opt; tree sum repeats shared pages; short-lived tools may be missed; OS cache not cleared; observer excluded but perturbs CPU/IO',uncovered=['adversarial/deep-CFG','runtime RSS/throughput','exact instantaneous compiler RSS proof'],release_authorized=False))
 save()
 def interrupted(signum,frame):raise KeyboardInterrupt('signal '+str(signum))
 signal.signal(signal.SIGTERM,interrupted)
 try:
  assert sys.platform=='darwin','actual performance mode requires Darwin; use --self-check elsewhere'
  assert not work.exists(),'independent fresh work root required';work.mkdir(parents=True)
  assert not any((d/'config.xiao').exists() for d in [work,*work.parents])
  # Calibrate time(1) RSS units by page-touching controlled allocations; preserve raw values.
  fixture=rec/'allocation-fixture.py';fixture.write_text('import sys,time\nn=int(sys.argv[1]); b=bytearray(n)\nfor i in range(0,n,4096): b[i]=1\nprint(n,flush=True)\ntime.sleep(.2)\n')
  values=[]
  for mb in [0,64,128]:
   log=rec/f'calibration-{mb}-time-l.txt';r=subprocess.run(['/usr/bin/time','-l','-o',str(log),sys.executable,str(fixture),str(mb*1048576)],capture_output=True,timeout=30);(rec/f'calibration-{mb}.stdout.log').write_bytes(r.stdout);(rec/f'calibration-{mb}.stderr.log').write_bytes(r.stderr);assert r.returncode==0;fields=parse_time(log.read_text());values.append(dict(allocated_bytes=mb*1048576,fields=fields,raw=log.name))
  scales=[unit_scale(values[0]['fields']['maximum resident set size'],x['fields']['maximum resident set size'],x['allocated_bytes']) for x in values[1:]];assert scales[0]==scales[1]
  version=subprocess.run(['sw_vers'],capture_output=True,text=True);calibration.update(values=values,time_maxresident_scale_to_bytes=scales[0],time_binary_sha256=sha(P('/usr/bin/time').read_bytes()),sw_vers=version.stdout,ps_rss_unit='documented KiB; multiplied1024 independently of time calibration');write(rec/'calibration.json',calibration);save()
  mf=json.loads(P(a.manifest).read_text());material['manifest_files']=mf['files'];sdk=P(a.sdk);cli=[__import__('shutil').which('bun'),str(repo/'cli/ts/src/main.ts')];assert cli[0]
  spec=importlib.util.spec_from_file_location('helper',repo/'docs/DevDocs/assets/23b/entry-20261213/probe-cli.py');helper=importlib.util.module_from_spec(spec);spec.loader.exec_module(helper)
  env=os.environ.copy();env.update(XIAO_CORE_PATH=str(P(a.core).resolve()),XIAO_RUNTIME_LIBRARY=str(P(a.runtime).resolve()),NO_COLOR='1',CARGO_BUILD_JOBS='2')
  for role,key in [('clang','XIAO_CLANG'),('llvm-as','XIAO_LLVM_AS'),('llc','XIAO_LLC'),('opt','XIAO_OPT')]:env[key]=next(f['path'] for f in mf['files'] if f['role']==role)
  for name in ['condition-no-else','sub-iterator','arithmetic-iterator']:
   for passes in [[],['sub','bcf','fla']]:
    for trial in range(1,6):
     label=name+'-'+('-'.join(passes) or 'plain')+'-'+str(trial);case=rec/label;case.mkdir();cwd=work/label;cwd.mkdir();source=cwd/(name+'.xiao');source.write_bytes((P(__file__).parent/'sources'/source.name).read_bytes());out=cwd/'artifact';out.write_bytes(b'previous executable');ir=cwd/'plain.ll';cache=cwd/'.xiao-cache';assert not cache.exists();env['XIAO_HOME']=str(cwd/'home')
     cmd=cli+['build',str(source),'-o',str(out),'-O0','--json']+(['-fla','-bcf','-sub','--obf-seed','1'] if passes else ['--emit-llvm',str(ir)])
     timed=['/usr/bin/time','-l','-o',str(case/'time-l.txt'),*cmd];row=dict(case=label,source=name,source_sha256=sha(source.read_bytes()),passes=passes,trial=trial,argv=cmd,timed_argv=timed,status='running');rows.append(row);save();observed={};seen={};tracked=set();samples=[];stop=threading.Event();errors=[]
     with (case/'cli.stdout.log').open('wb') as stdout,(case/'cli.stderr.log').open('wb') as stderr:
      start=time.perf_counter();proc=subprocess.Popen(timed,cwd=cwd,env=env,stdout=stdout,stderr=stderr,start_new_session=True)
      def watch():
       while not stop.is_set():
        try:
         processes=descendants(sample_ps(),proc.pid,tracked);samples.append(dict(seconds=time.perf_counter()-start,processes=processes,tree_rss=sum(p['rss_bytes'] for p in processes)))
         for stage in cwd.glob('.xiao-obf-*'):
          try:files=list(stage.iterdir())
          except OSError:continue
          for path in files:
           if path.name not in ['input.ll','obfuscated.ll','embedded.ll','report.json'] and not (path.name.startswith('xiao-obfuscated-') and path.suffix=='.o'):continue
           try:
            stat=path.stat();key=(stat.st_size,stat.st_mtime_ns)
            if seen.get(path)==key or stat.st_size>64*1048576:continue
            data=path.read_bytes();seen[path]=key
            if data:observed['backend.o' if path.suffix=='.o' else path.name]=data
           except OSError:pass
        except Exception as e:errors.append(repr(e))
        stop.wait(.05)
      thread=threading.Thread(target=watch,daemon=True);thread.start()
      try:row['exit']=proc.wait(timeout=380)
      except subprocess.TimeoutExpired:row['harness_timeout']=True;os.killpg(proc.pid,signal.SIGKILL);row['exit']=proc.wait()
      except BaseException as e:
       if proc.poll() is None:os.killpg(proc.pid,signal.SIGKILL)
       proc.wait();row.update(status='interrupted',error=repr(e),exit=proc.returncode);save(False);raise
      finally:row['wall_seconds']=time.perf_counter()-start;stop.set();thread.join(timeout=7)
     try:
      fields=parse_time((case/'time-l.txt').read_text());row['time_l']=fields;row['time_maxresident_bytes']=fields['maximum resident set size']*scales[0];row['response']=json.loads((case/'cli.stdout.log').read_bytes());error=row['response'].get('error',{});row.update(code=error.get('code',row['response'].get('code')),stage=error.get('phase'))
      if row['exit']:
       row.update(status='rejected' if row['code']=='X11-CLI-OBF-007' else 'failed',old_preserved=out.read_bytes()==b'previous executable',no_new_ir=not ir.exists(),no_success_cache=not any(cwd.glob('.xiao-cache/**/success.json')))
       assert all(row[k] for k in ['old_preserved','no_new_ir','no_success_cache']);raise AssertionError('required performance build rejected/failed')
      run=subprocess.run([str(out)],capture_output=True,timeout=30);(case/'run.stdout.log').write_bytes(run.stdout);(case/'run.stderr.log').write_bytes(run.stderr);result=(run.returncode,run.stdout,run.stderr);row.update(runtime_exit=run.returncode,stdout_hex=run.stdout.hex(),stderr_hex=run.stderr.hex(),exe_bytes=out.stat().st_size,exe_sha256=sha(out.read_bytes()));expected={'condition-no-else':b'1\n','sub-iterator':b'1\n','arithmetic-iterator':b'13\n'}[name];assert result==(0,expected,b'')
      if not passes:goldens[name]=result;(case/'plain.ll').write_bytes(ir.read_bytes());row['plain_ir']=dict(bytes=ir.stat().st_size,sha256=sha(ir.read_bytes()))
      else:
       assert result==goldens[name];identity=helper.embedded(out);write(case/'identity.json',identity);assert identity['budget_policy']==identity['tools']['budget']==POLICY and identity['config']['passes']==passes;row['counts']={p['pass']:sum(f['transformations'] for f in p['functions']) for p in identity['report']['passes']};assert all(row['counts'][p]>0 for p in passes);row['cache_hit']=json.loads(row['response']['value']['value'])['cache_hit'];assert row['cache_hit'] is False
       raw=observed['embedded.ll'];lines=raw.splitlines();main=[];inside=False
       for line in lines:
        if line.startswith(b'define ') and b' @main(' in line:inside=True
        if inside:main.append(line)
        if inside and line==b'}':inside=False
       final=canonical(observed['obfuscated.ll'])+b'\n'.join(main)+b'\n';assert sha(final)==identity['final_ir_sha256'] and sha(observed['input.ll'])==identity['source_ir_sha256'];row['ir']=dict(input_bytes=len(observed['input.ll']),final_bytes=len(final),growth=len(final)/len(observed['input.ll']),final_sha256=sha(final),matches_identity=True);assert row['ir']['growth']<=128 and len(final)<=67108864
      assert row['wall_seconds']<=300 and fields['real_seconds']<=300,'outer CLI wall exceeds300; distinct from product deadline';row['status']='success'
     except BaseException as e:
      if row['status']!='rejected':row['status']='failed'
      row['error']=repr(e);raise
     finally:
      peaks={}
      for sample in samples:
       for process in sample['processes']:
        key=(process['pid'],process['start_time']);old=peaks.get(key,dict(process,peak_rss=0));old['peak_rss']=max(old['peak_rss'],process['rss_bytes']);peaks[key]=old
      row.update(process_peaks=list(peaks.values()),sampled_tree_peak_rss=max((s['tree_rss'] for s in samples),default=None),sampling_errors=errors,sample_count=len(samples),actual_max_interval_seconds=max((b['seconds']-a['seconds'] for a,b in zip(samples,samples[1:])),default=None),finished=True)
      row['bun_processes']=[v for v in peaks.values() if P(v['command']).name.lower().startswith('bun')]
      row['rss_sampled_within_1GiB']=all(v['peak_rss']<=1073741824 for v in peaks.values()) if peaks else None
      if row['status']=='success' and (not samples or not row['bun_processes'] or not row['rss_sampled_within_1GiB']):
       row.update(status='failed',error='RSS sampling missing Bun or observed process exceeded1GiB')
      with gzip.open(case/'rss-samples.jsonl.gz','wt',encoding='utf-8') as f:
       for sample in samples:f.write(json.dumps(sample)+'\n')
      row['snapshots']={}
      for filename,data in observed.items():
       row['snapshots'][filename]=dict(bytes=len(data),sha256=sha(data),scope='last observed, only identity matching proves complete IR')
       with gzip.open(case/(filename+'.gz'),'wb') as f:f.write(data)
      row['object_bytes']=len(observed['backend.o']) if 'backend.o' in observed else None;write(case/'record.json',row);save()
     # Preserve receipts before removing exact regenerable public/cache files.
     for path in [out,*cwd.glob('.xiao-cache/**/artifact'),*cwd.glob('.xiao-cache/**/artifact.map')]:
      if path.is_file():path.unlink()
     print(label+': success',flush=True)
     assert row['status']=='success',row.get('error')
  assert len(rows)==30 and all(r['status']=='success' for r in rows);save(True)
 except BaseException:save(False);raise
if __name__=='__main__':main()

"""23C-3A serial actual CLI search and five independent cold builds per cell.

No product settings are changed. RSS is sampled, not an execution guarantee.
"""
import argparse,gzip,hashlib,importlib.util,json,os,pathlib,platform,re,shutil,subprocess,sys,threading,time
P=pathlib.Path
if os.name=='nt':
 sys.path.insert(0,'D:/Temp/23c-evidence-tools')
 import psutil
def sha(data):return hashlib.sha256(data).hexdigest()
def write(p,j):P(p).write_text(json.dumps(j,indent=2)+'\n',encoding='utf-8')
def canonical(data):return ('\n'.join('source_filename = "xiao-obfuscation"' if l.startswith('source_filename =') else l for l in data.decode().splitlines() if not l.startswith('; ModuleID ='))+'\n').encode()
def startup(data):
 out=[];inside=False
 for line in canonical(data).decode().splitlines():
  if line.startswith('define ') and ' @main(' in line:inside=True
  if inside:out.append(line)
  if inside and line=='}':inside=False
 return ('\n'.join(out)+'\n').encode() if out else b''
def processes(rootpid,known):
 result=[]
 if os.name=='nt':
  try:children=[psutil.Process(rootpid),*psutil.Process(rootpid).children(recursive=True)]
  except psutil.Error:children=[]
  for child in children:
   try:result.append(dict(pid=child.pid,ppid=child.ppid(),name=child.name(),rss=child.memory_info().rss))
   except psutil.Error:pass
 else:
  entries={}
  for d in P('/proc').iterdir():
   if not d.name.isdigit():continue
   try:
    s=(d/'stat').read_text();at=s.rfind(')');fields=s[at+2:].split();rss=int(fields[21])*os.sysconf('SC_PAGE_SIZE');entries[int(d.name)]=dict(pid=int(d.name),ppid=int(fields[1]),name=s[s.find('(')+1:at],rss=rss)
   except (OSError,ValueError,IndexError):pass
  selected={rootpid,*known}
  for _ in range(12):
   added={pid for pid,e in entries.items() if e['ppid'] in selected}
   if added<=selected:break
   selected|=added
  result=[e for pid,e in entries.items() if pid in selected]
 return result
def main():
 p=argparse.ArgumentParser()
 for k in ['repo','core','runtime','sdk','manifest','work','receipt']:p.add_argument('--'+k,required=True)
 p.add_argument('--mode',choices=['all','search'],default='all')
 p.add_argument('--seed',default='1')
 p.add_argument('--search-sources',default='condition-no-else,condition-empty,iterator-break,iterator-empty,condition-call,condition-elif')
 a=p.parse_args();repo=P(a.repo).resolve();rec=P(a.receipt).resolve();work=P(a.work).resolve();sdk=P(a.sdk);rec.mkdir(parents=True,exist_ok=True);work.mkdir(parents=True,exist_ok=True)
 assert not any((d/'config.xiao').exists() for d in [work,*work.parents])
 mf=json.loads(P(a.manifest).read_text());env=os.environ.copy();env.update(XIAO_CORE_PATH=str(P(a.core).resolve()),XIAO_RUNTIME_LIBRARY=str(P(a.runtime).resolve()),NO_COLOR='1',CARGO_BUILD_JOBS='2')
 for role,key in [('clang','XIAO_CLANG'),('llvm-as','XIAO_LLVM_AS'),('llc','XIAO_LLC'),('opt','XIAO_OPT')]:env[key]=next(f['path'] for f in mf['files'] if f['role']==role)
 cli=[shutil.which('bun'),str(repo/'cli/ts/src/main.ts')];assert cli[0]
 spec=importlib.util.spec_from_file_location('helper',repo/'docs/DevDocs/assets/23b/entry-20261213/probe-cli.py');helper=importlib.util.module_from_spec(spec);spec.loader.exec_module(helper)
 sources=rec/'sources';sources.mkdir(exist_ok=True)
 for f in P(__file__).parent.joinpath('sources').glob('*.xiao'):shutil.copyfile(f,sources/f.name)
 for name in ['control','arithmetic-iterator','sub-iterator','condition']:
  shutil.copyfile(repo/'docs/DevDocs/assets/23c/entry-20261214/semantics/sources'/(name+'.xiao'),sources/(name+'.xiao'))
 rows=[];goldens={};plain_ir={};summary=rec/'summary.json'
 provenance=dict(core_sha256=sha(P(a.core).read_bytes()),runtime_sha256=sha(P(a.runtime).read_bytes()),manifest_sha256=sha(P(a.manifest).read_bytes()),host=platform.uname()._asdict(),python=platform.python_version(),budgets='unchanged 50x / 64MiB / 300s / 1GiB',measurement='20ms requested polling, actual timestamps recorded; Windows psutil working set, Linux /proc stat resident pages; tree sum sampled simultaneously; plugin shares opt address space; runner/snapshot/compression excluded',head=subprocess.check_output(['git','-C',str(repo),'rev-parse','HEAD'],text=True).strip())
 shutil.copyfile(a.manifest,rec/'compiled-manifest.json')
 def save(done=False):write(summary,dict(provenance=provenance,records=rows,complete=done,release_authorized=False,thresholds_approved=False))
 def call(group,name,level,passes,trial):
  label=f'{group}-{name}-O{level}-'+('-'.join(passes) or 'plain')+f'-{trial}';case=rec/label;case.mkdir();cwd=work/label;cwd.mkdir();source=cwd/(name+'.xiao');shutil.copyfile(sources/source.name,source);env['XIAO_HOME']=str(cwd/'home');out=cwd/'artifact.exe';out.write_bytes(b'previous executable');ir=cwd/'artifact.ll';cache=cwd/'.xiao-cache';assert not cache.exists()
  cmd=cli+['build',str(source),'-o',str(out),f'-O{level}','--json']+['-'+s for s in passes]
  if passes:cmd+=['--obf-seed',a.seed]
  else:cmd+=['--emit-llvm',str(ir)]
  row=dict(case=label,group=group,source=name,source_sha256=sha(source.read_bytes()),level=level,passes=passes,trial=trial,argv=cmd,status='running');rows.append(row);save()
  seen={};observed={};samples=[];stop=threading.Event();known=set();peak_by_pid={};watch_errors=[]
  with (case/'cli.stdout.log').open('wb') as stdout,(case/'cli.stderr.log').open('wb') as stderr:
   start=time.perf_counter();proc=subprocess.Popen(cmd,cwd=cwd,env=env,stdout=stdout,stderr=stderr)
   def watch():
    while not stop.is_set():
     tick=time.perf_counter()-start;entries=processes(proc.pid,known);known.update(e['pid'] for e in entries)
     samples.append(dict(seconds=tick,processes=entries,tree_rss=sum(e['rss'] for e in entries)))
     for e in entries:
      previous=peak_by_pid.get(e['pid'],dict(e,peak_rss=0));previous['peak_rss']=max(previous['peak_rss'],e['rss']);peak_by_pid[e['pid']]=previous
     for d in cwd.glob('.xiao-obf-*'):
      try:files=list(d.iterdir())
      except OSError:continue
      for path in files:
       if path.name not in ['input.ll','optimized.ll','obfuscated.ll','embedded.ll','report.json'] and not (path.name.startswith('xiao-obfuscated-') and path.suffix=='.o'):continue
       try:
        stat=path.stat();signature=(stat.st_size,stat.st_mtime_ns)
        if seen.get(path)==signature or stat.st_size>64*1024*1024:continue
        data=path.read_bytes();seen[path]=signature
        if data:observed['backend.o' if path.suffix=='.o' else path.name]=data
       except OSError:pass
     stop.wait(.02)
   thread=threading.Thread(target=watch,daemon=True);thread.start()
   try:code=proc.wait(timeout=380)
   except subprocess.TimeoutExpired:proc.kill();code=proc.wait();row['harness_timeout']=True
   elapsed=time.perf_counter()-start;stop.set();thread.join(timeout=5)
  row.update(exit=code,wall_seconds=elapsed,sampled_tree_peak_rss=max((s['tree_rss'] for s in samples),default=0),process_peaks=list(peak_by_pid.values()),sample_count=len(samples))
  gaps=[b['seconds']-a['seconds'] for a,b in zip(samples,samples[1:])];row['poll_interval_seconds']=dict(requested=.02,max=max(gaps,default=0),mean=sum(gaps)/len(gaps) if gaps else None)
  with gzip.open(case/'rss-samples.jsonl.gz','wt',encoding='utf-8') as f:
   for sample in samples:f.write(json.dumps(sample)+'\n')
  try:
   result=json.loads((case/'cli.stdout.log').read_bytes());row['response']=result;error=result.get('error',{});row.update(code=error.get('code'),stage=error.get('phase'))
   if code:
    row.update(old_preserved=out.read_bytes()==b'previous executable',no_new_ir=not ir.exists(),no_success_cache=not any(cwd.glob('.xiao-cache/**/success.json')))
    assert all(row[k] for k in ['old_preserved','no_new_ir','no_success_cache'])
    row['status']='rejected' if row['code'] in ['X11-CLI-OBF-007','X11-CLI-OBF-008'] else 'failed'
   else:
    row.update(exe_bytes=out.stat().st_size,exe_sha256=sha(out.read_bytes()))
    runtime_start=time.perf_counter();run=subprocess.run([str(out)],capture_output=True,timeout=30);row.update(runtime_seconds=time.perf_counter()-runtime_start,runtime_exit=run.returncode,stdout_hex=run.stdout.hex(),stderr_hex=run.stderr.hex());(case/'run.stdout.log').write_bytes(run.stdout);(case/'run.stderr.log').write_bytes(run.stderr)
    value=(run.returncode,run.stdout,run.stderr)
    if not passes:
     assert run.returncode==0 and not run.stderr;goldens[(name,level)]=value;plain_ir[(name,level)]=ir.read_bytes();(case/'plain.ll').write_bytes(ir.read_bytes())
    else:
     row['semantic_equal']=value==goldens[(name,level)];assert row['semantic_equal'];identity=helper.embedded(out);write(case/'identity.json',identity);row['counts']={e['pass']:sum(f['transformations'] for f in e['functions']) for e in identity['report']['passes']};assert all(row['counts'][s]>0 for s in passes);row['cache_hit']=json.loads(result['value']['value'])['cache_hit'];assert row['cache_hit'] is False;row['identity']=dict(source_ir_sha256=identity['source_ir_sha256'],startup_sha256=identity['startup_sha256'],final_ir_sha256=identity['final_ir_sha256'])
    row['status']='success'
  except Exception as error:row.update(status='failed',error=repr(error))
  row['snapshots']={}
  for filename,data in observed.items():
   row['snapshots'][filename]=dict(bytes=len(data),sha256=sha(data),note='last read; may race writer, completeness checked against identity where available')
   with gzip.open(case/(filename+'.gz'),'wb') as f:f.write(data)
   if filename=='report.json':
    try:report=json.loads(data);write(case/'report.json',report);row['per_function']=[dict(name=f['name'],insts=f.get('insts'),passes=f.get('passes'),budget=f.get('budget')) for f in report['functions']]
    except ValueError:pass
  if 'input.ll' in observed and 'obfuscated.ll' in observed:
   startbytes=startup(observed.get('embedded.ll',plain_ir.get((name,level),b'')));final=canonical(observed['obfuscated.ll'])+startbytes
   row['ir']=dict(input_bytes=len(observed['input.ll']),optimized_bytes=len(observed.get('optimized.ll',b'')),obfuscated_bytes=len(observed['obfuscated.ll']),startup_bytes=len(startbytes),reconstructed_final_bytes=len(final),growth_with_startup=len(final)/len(observed['input.ll']),growth_without_startup=len(observed['obfuscated.ll'])/len(observed['input.ll']),final_sha256=sha(final),method='canonical observed obfuscated.ll plus main from embedded.ll or same-O plain CLI IR')
   if 'identity' in row:row['ir']['matches_identity']=sha(final)==row['identity']['final_ir_sha256'] and sha(observed['input.ll'])==row['identity']['source_ir_sha256'];assert row['ir']['matches_identity']
  row['object_bytes']=len(observed['backend.o']) if 'backend.o' in observed else None
  if row['status']=='success' and len(passes)==3:
   objdump=sdk/'bin'/('llvm-objdump.exe' if os.name=='nt' else 'llvm-objdump')
   if objdump.is_file():
    target=out
    if 'backend.o' in observed:target=cwd/'captured-backend.o';target.write_bytes(observed['backend.o'])
    command=[str(objdump),'--disassemble-symbols=xiao_entry',str(target)];disassembly=subprocess.run(command,capture_output=True,timeout=60)
    (case/'machine-code.stdout.log').write_bytes(disassembly.stdout);(case/'machine-code.stderr.log').write_bytes(disassembly.stderr)
    row['machine_code']=dict(argv=command,exit=disassembly.returncode,bytes=len(disassembly.stdout),sha256=sha(disassembly.stdout),scope='user entry of captured backend object' if target!=out else 'user entry of real CLI executable')
    if target!=out:target.unlink()
  row['finished']=True;write(case/'record.json',row);save();print(label+': '+row['status']+' '+str(row.get('code'))+' wall='+str(round(elapsed,3))+' rss='+str(row['sampled_tree_peak_rss']),flush=True)
  # Exact enumerated regenerable outputs only, after recording digests and bytes.
  cleanup=[]
  for path in [out,*cwd.glob('.xiao-cache/**/artifact'),*cwd.glob('.xiao-cache/**/artifact.map')]:
   if path.is_file():cleanup.append(dict(path=str(path),bytes=path.stat().st_size,sha256=sha(path.read_bytes())));path.unlink()
  write(case/'cleanup.json',cleanup)
  return row
 search=a.search_sources.split(',')
 for name in search:
  call('search',name,0,[],1);call('search',name,0,['sub','bcf','fla'],1)
 for name in [n for n in ['condition-no-else','iterator-empty'] if n in search]:
  call('search',name,1,[],1);call('search',name,1,['sub','bcf','fla'],1)
 cells=[('control',0,[[],['fla'],['bcf']]),('arithmetic-iterator',0,[[],['sub'],['bcf','fla'],['sub','bcf','fla']]),('sub-iterator',0,[[],['sub'],['sub','bcf','fla']]),('condition',0,[[],['bcf','fla'],['sub','bcf','fla']]),('arithmetic-iterator',2,[[],['sub'],['fla']])]
 if a.mode=='all':
  for name,level,configs in cells:
   for passes in configs:
    for trial in range(1,6):call('cold',name,level,passes,trial)
 save(True)
if __name__=='__main__':main()

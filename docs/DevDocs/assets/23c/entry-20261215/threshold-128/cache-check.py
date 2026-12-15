"""Actual CLI triple miss/hit/source-variant/restore with counted identity."""
import argparse,hashlib,importlib.util,json,os,pathlib,shutil,subprocess
P=pathlib.Path
p=argparse.ArgumentParser()
for k in ['repo','core','runtime','manifest','work','receipt']:p.add_argument('--'+k,required=True)
a=p.parse_args();repo=P(a.repo);work=P(a.work);rec=P(a.receipt);work.mkdir(parents=True);rec.mkdir(parents=True,exist_ok=True);m=json.loads(P(a.manifest).read_text());env=os.environ.copy();env.update(XIAO_CORE_PATH=a.core,XIAO_RUNTIME_LIBRARY=a.runtime,XIAO_HOME=str(work/'home'),NO_COLOR='1')
for role,key in [('clang','XIAO_CLANG'),('llvm-as','XIAO_LLVM_AS'),('llc','XIAO_LLC'),('opt','XIAO_OPT')]:env[key]=next(f['path'] for f in m['files'] if f['role']==role)
spec=importlib.util.spec_from_file_location('helper',repo/'docs/DevDocs/assets/23b/entry-20261213/probe-cli.py');helper=importlib.util.module_from_spec(spec);spec.loader.exec_module(helper)
source=work/'sample.xiao';original=(repo/'docs/DevDocs/assets/23c/entry-20261215/perf/sources/condition-no-else.xiao').read_text();source.write_text(original);rows=[];golden=None
for label,passes,hit in [('plain',[],None),('base',['sub','bcf','fla'],False),('repeat',['sub','bcf','fla'],True),('variant',['sub','bcf','fla'],False),('restore',['sub','bcf','fla'],True)]:
 if label=='variant':source.write_text(original+'\n')
 if label=='restore':source.write_text(original)
 out=work/(label+'.exe');out.write_bytes(b'previous');cmd=[shutil.which('bun'),str(repo/'cli/ts/src/main.ts'),'build',str(source),'-o',str(out),'-O0','--json']+['-'+s for s in passes]
 if passes:cmd+=['--obf-seed','1']
 result=subprocess.run(cmd,cwd=work,env=env,capture_output=True,timeout=380);(rec/(label+'.stdout.log')).write_bytes(result.stdout);(rec/(label+'.stderr.log')).write_bytes(result.stderr);row=dict(case=label,argv=cmd,exit=result.returncode,response=json.loads(result.stdout));rows.append(row)
 def save(done=False):(rec/'summary.json').write_text(json.dumps(dict(records=rows,complete=done,release_authorized=False),indent=2)+'\n')
 save();assert result.returncode==0,row
 run=subprocess.run([str(out)],capture_output=True,timeout=30);row.update(runtime_exit=run.returncode,stdout_hex=run.stdout.hex(),stderr_hex=run.stderr.hex(),exe_sha256=hashlib.sha256(out.read_bytes()).hexdigest());observed=(run.returncode,run.stdout,run.stderr)
 if not passes:assert observed==(0,b'1\n',b'');golden=observed
 else:
  assert observed==golden;identity=helper.embedded(out);(rec/(label+'.identity.json')).write_text(json.dumps(identity,indent=2)+'\n');assert identity['budget_policy']=='23c-128x-64MiB-300s-1GiB-v1' and identity['tools']['budget']==identity['budget_policy'];row['counts']={p['pass']:sum(f['transformations'] for f in p['functions']) for p in identity['report']['passes']};assert all(v>0 for v in row['counts'].values());row['cache_hit']=json.loads(row['response']['value']['value'])['cache_hit'];assert row['cache_hit']==hit
 save()
assert rows[1]['exe_sha256']==rows[2]['exe_sha256']==rows[4]['exe_sha256'];save(True)

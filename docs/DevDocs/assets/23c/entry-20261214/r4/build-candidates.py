"""Build compiled-manifest candidates in an archived source tree, never edit product files."""
import argparse,copy,hashlib,json,os,pathlib,shutil,subprocess
P=pathlib.Path
def sha(p):return hashlib.sha256(P(p).read_bytes()).hexdigest()
def main():
 p=argparse.ArgumentParser()
 for k in ['repo','snapshot','target','work','receipt']:p.add_argument('--'+k,required=True)
 p.add_argument('--cases',default='registration,illegal-ir,extra,sdk,plugin,architecture')
 a=p.parse_args();repo=P(a.repo).resolve();snap=P(a.snapshot);work=P(a.work);rec=P(a.receipt);rec.mkdir(parents=True,exist_ok=True)
 base=json.loads((repo/'core/rust/crates/xiao-codegen-llvm/src/obfuscation/windows.json').read_text());mf=snap/'core/rust/crates/xiao-codegen-llvm/src/obfuscation/windows.json';rows=[]
 baseline=work/'baseline-core.exe';sdk=P('D:/LLVM23-full/clang+llvm-23.1.7-x86_64-pc-windows-msvc');runtime=repo/'core/rust/target/release/xiao_runtime.lib';probe=repo/'docs/DevDocs/assets/23c/entry-20261214/r4/probe-material-cli.py'
 def run(label,cmd,env=None):
  r=subprocess.run(cmd,env=env,capture_output=True,timeout=1200);(rec/(label+'.stdout.log')).write_bytes(r.stdout);(rec/(label+'.stderr.log')).write_bytes(r.stderr);assert r.returncode==0,(label,r.returncode,r.stderr[-3000:]);return r
 for case in a.cases.split(','):
  row=dict(case=case,status='failed');rows.append(row)
  try:
   m=copy.deepcopy(base)
   if case in ['registration','illegal-ir','architecture','plugin']:
    if case=='architecture':
     candidate=work/'wrong-x86.dll';shutil.copyfile('C:/Windows/SysWOW64/kernel32.dll',candidate)
    elif case=='plugin':
     original=P(next(f['path'] for f in m['files'] if f['role']=='plugin'));candidate=work/'overlay-plugin.dll';shutil.copyfile(original,candidate)
     with candidate.open('ab') as f:f.write(b'XIAO-R4-NONLOADED-OVERLAY-1\n')
     row['base_material_sha256']=sha(original)
    else:candidate=work/(case+'.dll')
    for f in m['files']:
     if f['role']=='plugin':f.update(path=str(candidate),sha256=sha(candidate))
   elif case in ['opt','clang','llc','linker']:
    original=P(next(f['path'] for f in m['files'] if f['role']==case));folder=work/(case+'-tools');folder.mkdir(exist_ok=True);candidate=folder/original.name;shutil.copyfile(original,candidate)
    if case=='opt':
     for f in m['files']:
      src=P(f['path'])
      if f['role']=='dependency' and src.parent==original.parent:
       dest=folder/src.name;shutil.copyfile(src,dest);f['path']=str(dest)
    before=run(case+'-original-version',[str(original),'--version']).stdout
    with candidate.open('ab') as f:f.write(b'XIAO-R4-NONLOADED-TOOL-OVERLAY-1\n')
    after=run(case+'-variant-version',[str(candidate),'--version']).stdout
    assert before.splitlines()[0]==after.splitlines()[0]
    row["version_full_stdout_equal"]=before==after
    for f in m['files']:
     if f['role']==case:f.update(path=str(candidate),sha256=sha(candidate))
    row.update(base_material_sha256=sha(original),version_banner_equal=True)
   elif case=='extra':
    candidate=P('D:/Temp/23c1a-runtime/unused.obj');m['link_inputs'].append(str(candidate))
   elif case=='sdk':
    original=P(m['link_inputs'][0]);candidate=work/original.name;shutil.copyfile(original,candidate)
    run('sdk-ar',[str(sdk/'bin/llvm-ar.exe'),'r',str(candidate),'D:/Temp/23c1a-runtime/unused.obj'])
    m['link_inputs'][0]=str(candidate)
    for f in m['files']:
     if P(f['path'])==original:f.update(path=str(candidate),sha256=sha(candidate))
    row['base_material_sha256']=sha(original)
   else:raise ValueError(case)
   row['variant_material_sha256']=sha(candidate)
   mf.write_text(json.dumps(m,indent=2)+'\n');manifest=rec/(case+'.manifest.json');manifest.write_bytes(mf.read_bytes());row['manifest_sha256']=sha(manifest)
   env=os.environ.copy();env.update(CARGO_BUILD_JOBS='2',CARGO_PROFILE_DEV_OPT_LEVEL='1',CARGO_TARGET_DIR=a.target)
   run(case+'-build',['cargo','build','--locked','--manifest-path',str(snap/'core/rust/Cargo.toml'),'-p','xiao-driver','--bin','xiao-core'],env)
   core=work/(case+'-core.exe');shutil.copyfile(P(a.target)/'debug/xiao-core.exe',core);row['core_sha256']=sha(core)
   cmd=['python',str(probe),'--core',str(core),'--runtime',str(runtime),'--sdk',str(sdk),'--manifest',str(manifest),'--work','D:/Temp/23c1a-runtime','--summary',str(rec/(case+'.json')),'--label',case]
   fault=case in ['registration','illegal-ir','architecture']
   if fault:cmd+=['--fault']
   run(case+'-cli',cmd)
   row.update(status='rejected' if fault else 'success',scope='matched compiled manifest actual CLI')
   if not fault:
    run(case+'-restore',['python',str(probe),'--core',str(baseline),'--runtime',str(runtime),'--sdk',str(sdk),'--manifest',str(repo/'core/rust/crates/xiao-codegen-llvm/src/obfuscation/windows.json'),'--work','D:/Temp/23c1a-runtime','--summary',str(rec/(case+'-restored.json')),'--label',case+'-restored','--cache-expect','hit'])
    row['restored_original_core_hit']=True;row['core_sha_confounds_material_only_causality']=True
  except Exception as e:row['error']=str(e)[-5000:]
  (rec/('tool-matrix.json' if a.cases.startswith('opt') else 'candidate-matrix.json')).write_text(json.dumps(dict(records=rows,complete=False,release_authorized=False),indent=2)+'\n')
 (rec/('tool-matrix.json' if a.cases.startswith('opt') else 'candidate-matrix.json')).write_text(json.dumps(dict(records=rows,complete=True,release_authorized=False),indent=2)+'\n')
if __name__=='__main__':main()

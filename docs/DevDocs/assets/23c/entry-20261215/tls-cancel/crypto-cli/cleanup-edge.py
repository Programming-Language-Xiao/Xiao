"""Remove only 23C-TLS-EDGE local caches/temporary keys; retain executables and raw receipts."""
import hashlib,json,os,pathlib,shutil,stat
def remove_readonly(function,path,error):
 os.chmod(path,stat.S_IWRITE);function(path)
P=pathlib.Path;r=P(__file__).resolve().parent;windows=os.name=='nt'
works=[('D:/Temp/23c-edge-work-win','windows','cleanup-windows-edge.json')] if windows else [('/root/23c-edge-work-linux','linux','cleanup-linux-edge.json')]
rows=[]
for name,platform,outname in works:
 work=P(name).resolve()
 if not work.is_dir():continue
 removed=[];retained=[]
 for f in sorted(work.rglob('*')):
  if not f.is_file():continue
  rel=f.relative_to(work).as_posix()
  if f.suffix=='.exe' or rel.count('/')==0 and f.name.startswith('https-') and not f.name.endswith(('.log','.json','.cancel')) and not f.name.endswith('.xiao'):
   retained.append(dict(path=str(f),bytes=f.stat().st_size,sha256=hashlib.sha256(f.read_bytes()).hexdigest()))
 for sub in ['.xiao-cache','home','capabilities/.xiao-cache','capabilities/home','capabilities/.xiao-staging']:
  target=(work/sub).resolve();assert work in target.parents
  if target.is_dir():
   size=sum(f.stat().st_size for f in target.rglob('*') if f.is_file());shutil.rmtree(target,onexc=remove_readonly);removed.append(dict(path=str(target),bytes=size))
 for staging in sorted(work.glob('.xiao-obf-*')):
  size=sum(f.stat().st_size for f in staging.rglob('*') if f.is_file());shutil.rmtree(staging,onexc=remove_readonly);removed.append(dict(path=str(staging),bytes=size))
 for key in sorted(work.rglob('*')):
  if key.is_file() and key.name in {'server-key.pem','untrusted-key.pem','untrusted.csr'}:
   key.unlink();removed.append(dict(path=str(key),private_key=key.name!='untrusted.csr'))
 private_keys_absent=not any(f.is_file() and f.name in {'server-key.pem','untrusted-key.pem'} for f in work.rglob('*'))
 rows.append(dict(platform=platform,work=str(work),retained_binaries=retained,removed=removed,private_keys_absent=private_keys_absent))
out=r/'edge-v1'/outname;out.parent.mkdir(parents=True,exist_ok=True);out.write_text(json.dumps(rows,indent=2)+'\n',encoding='utf-8');print('cleanup-edge: retained receipts/executables; removed bytes',sum(x.get('bytes',0) for row in rows for x in row['removed']))

"""Remove only 23C-TLS-PASSES v6 local caches/temporary keys; retain executables and raw receipts."""
import hashlib,json,os,pathlib,shutil,stat
def remove_readonly(function,path,error):
 os.chmod(path,stat.S_IWRITE);function(path)
P=pathlib.Path;r=P(__file__).resolve().parent;windows=os.name=='nt';base=P('D:/Temp' if windows else '/root').resolve()
entries=[('23ctls-cap-win-v6','windows-v6'),('23ctls-cap-win-v6caps','windows-capabilities-v6'),('23ctls-cap-win-v6-initial','windows-v6-initial-stopped')] if windows else [('23ctls-cap-linux-v6','linux-v6'),('23ctls-cap-linux-v6caps','linux-capabilities-v6'),('23ctls-cap-linux-v6-initial','linux-v6-initial-probe-error'),('23ctls-cap-linux-v6-initial-skip','linux-v6-initial-unsupported-skip'),('23ctls-cap-linux-v6caps-initial','linux-capabilities-v6-initial-core')]
rows=[]
for name,receipt in entries:
 work=(base/name).resolve();assert work.parent==base and work.name.startswith('23ctls-cap-')
 if not work.is_dir():continue
 public=work/'untrusted.pem'
 if public.exists():
  target=r/receipt/'untrusted-public.pem'
  if not target.exists():shutil.copyfile(public,target)
 row=dict(work=str(work),retained_binaries=[],removed=[])
 candidates=list(work.iterdir())+list((work/'build').glob('*')) if (work/'build').is_dir() else list(work.iterdir())
 for f in sorted(set(candidates)):
  if f.is_file() and f.suffix=='.exe':
   row['retained_binaries'].append(dict(path=str(f),bytes=f.stat().st_size,sha256=hashlib.sha256(f.read_bytes()).hexdigest()))
 for relative in ['.xiao-cache','home/cache','.xiao-staging']:
  target=(work/relative).resolve();assert work in target.parents
  if target.is_dir():
   size=sum(f.stat().st_size for f in target.rglob('*') if f.is_file());shutil.rmtree(target,onexc=remove_readonly);row['removed'].append(dict(path=str(target),bytes=size))
 for staging in sorted(work.glob('.xiao-obf-*')):
  size=sum(f.stat().st_size for f in staging.rglob('*') if f.is_file());shutil.rmtree(staging,onexc=remove_readonly);row['removed'].append(dict(path=str(staging),bytes=size))
 for keyname in ['server-key.pem','untrusted-key.pem']:
  key=work/keyname
  if key.exists():key.unlink();row['removed'].append(dict(path=str(key),private_key=True))
 rows.append(row)
out=r/('cleanup-windows-v6.json' if windows else 'cleanup-linux-v6.json');out.write_text(json.dumps(rows,indent=2)+'\n');print('cleanup-v6: retained receipts/executables; removed bytes',sum(x.get('bytes',0) for row in rows for x in row['removed']))

"""Remove only 23C-C2 v4 local caches/temporary keys; retain executables and raw receipts."""
import hashlib,json,os,pathlib,shutil,stat
def remove_readonly(function,path,error):
 os.chmod(path,stat.S_IWRITE);function(path)
P=pathlib.Path;r=P(__file__).resolve().parent;windows=os.name=='nt';base=P('D:/Temp' if windows else '/root').resolve()
entries=[('23ctls-cap-win-v4','windows-v4'),('23ctls-cap-win-v4caps','windows-capabilities-v4'),('23c-c2-example-win','obfuscation-example-windows')] if windows else [('23ctls-cap-linux-v4','linux-v4'),('23ctls-cap-linux-v4caps','linux-capabilities-v4')]
rows=[]
for name,receipt in entries:
 work=(base/name).resolve();assert work.parent==base and work.name.startswith(('23ctls-cap-','23c-c2-example-'))
 if not work.is_dir():continue
 public=work/'untrusted.pem'
 if public.exists():
  target=r/receipt/'untrusted-public.pem'
  if not target.exists():shutil.copyfile(public,target)
 row=dict(work=str(work),retained_binaries=[],removed=[])
 candidates=list(work.iterdir())+list((work/'build').glob('*')) if (work/'build').is_dir() else list(work.iterdir())
 for f in sorted(set(candidates)):
  if f.is_file() and (f.suffix=='.exe' or f.name in ['https-plain','https-fla','https-repeat','plain-noext','selected.xiaoc','crypto.xar']):
   row['retained_binaries'].append(dict(path=str(f),bytes=f.stat().st_size,sha256=hashlib.sha256(f.read_bytes()).hexdigest()))
 for relative in ['.xiao-cache','home/cache','.xiao-staging']:
  target=(work/relative).resolve();assert work in target.parents
  if target.is_dir():
   size=sum(f.stat().st_size for f in target.rglob('*') if f.is_file());shutil.rmtree(target,onexc=remove_readonly);row['removed'].append(dict(path=str(target),bytes=size))
 for keyname in ['server-key.pem','untrusted-key.pem']:
  key=work/keyname
  if key.exists():key.unlink();row['removed'].append(dict(path=str(key),private_key=True))
 rows.append(row)
out=r/('cleanup-windows-v4.json' if windows else 'cleanup-linux-v4.json');out.write_text(json.dumps(rows,indent=2)+'\n');print('cleanup-v4: retained receipts/executables; removed bytes',sum(x.get('bytes',0) for row in rows for x in row['removed']))

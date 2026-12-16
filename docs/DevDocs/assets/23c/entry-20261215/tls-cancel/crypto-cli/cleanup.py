"""Remove only this batch's local caches/temporary keys; retain executables and raw receipts."""
import hashlib,json,os,pathlib,shutil,stat
def remove_readonly(function,path,error):
 os.chmod(path,stat.S_IWRITE);function(path)
P=pathlib.Path;r=P(__file__).resolve().parent;windows=os.name=='nt';base=P('D:/Temp' if windows else '/root').resolve();names=['23ctls-cap-win','23ctls-cap-win-v2','23ctls-cap-win-v3','23ctls-cap-wincaps'] if windows else ['23ctls-cap-linux','23ctls-cap-linux-v3','23ctls-cap-linuxcaps'];rows=[]
for name in names:
 work=(base/name).resolve();assert work.parent==base and work.name.startswith('23ctls-cap-')
 if not work.is_dir():continue
 receipt={'23ctls-cap-win':'windows','23ctls-cap-win-v2':'windows-v2','23ctls-cap-win-v3':'windows-v3','23ctls-cap-linux':'linux','23ctls-cap-linux-v3':'linux-v3'}.get(name)
 public=work/'untrusted.pem'
 if receipt and public.exists():shutil.copyfile(public,r/receipt/'untrusted-public.pem')
 row=dict(work=str(work),retained_binaries=[],removed=[])
 for f in work.iterdir():
  if f.is_file() and (f.suffix=='.exe' or f.name in ['https-plain','https-fla','https-repeat','selected.xiaoc','crypto.xar']):row['retained_binaries'].append(dict(path=str(f),bytes=f.stat().st_size,sha256=hashlib.sha256(f.read_bytes()).hexdigest()))
 for relative in ['.xiao-cache','home/cache','.xiao-staging']:
  target=(work/relative).resolve();assert work in target.parents
  if target.is_dir():
   size=sum(f.stat().st_size for f in target.rglob('*') if f.is_file());shutil.rmtree(target,onexc=remove_readonly);row['removed'].append(dict(path=str(target),bytes=size))
 for name in ['server-key.pem','untrusted-key.pem']:
  key=work/name
  if key.exists():key.unlink();row['removed'].append(dict(path=str(key),private_key=True))
 rows.append(row)
(r/('cleanup-windows.json' if windows else 'cleanup-linux.json')).write_text(json.dumps(rows,indent=2)+'\n');print('cleanup: retained receipts/executables; removed bytes',sum(x.get('bytes',0) for row in rows for x in row['removed']))

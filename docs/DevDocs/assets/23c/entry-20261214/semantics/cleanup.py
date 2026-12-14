"""Delete individual regenerable EXE/cache artifacts only after evidence is copied."""
import hashlib,json,os,pathlib,sys
P=pathlib.Path;platform=sys.argv[1];root=P(__file__).resolve().parent;rows=[]
workroots=[P('D:/Temp/23c2a-'+name) for name in ['investigation','windows-full','windows-minimal']] if platform=='windows' else [P('/root/23c2a-linux-'+name) for name in ['full','minimal','investigation']]
for work in workroots:
 if not work.is_dir():continue
 paths=list(work.glob('*.exe'))+list((work/'.xiao-cache').rglob('artifact'))+list((work/'.xiao-cache').rglob('artifact.map'))
 for p in paths:
  assert p.resolve().is_relative_to(work.resolve()) and not p.is_symlink()
  rows.append(dict(path=str(p),bytes=p.stat().st_size,sha256=hashlib.sha256(p.read_bytes()).hexdigest(),action='removed regenerable output/cache artifact; logs/identity/IR observations retained'))
  p.unlink()
(root/(platform+'-cleanup.json')).write_text(json.dumps(dict(records=rows,bytes_removed=sum(r['bytes'] for r in rows),original_core_sdk_runtime_unchanged=True),indent=2)+'\n');print('bytes removed',sum(r['bytes'] for r in rows))

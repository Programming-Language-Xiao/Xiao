"""Enumerated probe artifacts only; preserve raw receipts and original core/materials."""
import hashlib,json,os,pathlib,sys
P=pathlib.Path;platform=sys.argv[1];receipt=P(__file__).resolve().parent/platform;roots=[P('D:/Temp/23c4a-win-'+n) for n in ['cache','quick']] if platform=='windows' else [P('/root/23c4a-linux-'+n) for n in ['cache','quick']];rows=[]
for root in roots:
 if not root.is_dir():continue
 for p in [*root.glob('*.exe'),*root.glob('.xiao-cache/**/artifact'),*root.glob('.xiao-cache/**/artifact.map')]:
  assert p.resolve().is_relative_to(root.resolve()) and not p.is_symlink()
  rows.append(dict(path=str(p),bytes=p.stat().st_size,sha256=hashlib.sha256(p.read_bytes()).hexdigest()));p.unlink()
(receipt/'cleanup.json').write_text(json.dumps(dict(bytes_removed=sum(r['bytes'] for r in rows),records=rows,scope='only regenerable EXE/cache artifact; core SDK Runtime raw logs identity IR object snapshots preserved'),indent=2)+'\n');print('removed bytes',sum(r['bytes'] for r in rows))

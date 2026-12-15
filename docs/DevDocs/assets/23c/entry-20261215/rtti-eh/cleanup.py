"""Only enumerated plugin build intermediates and CLI cache outputs; keep variants/source."""
import hashlib,json,os,pathlib,sys
P=pathlib.Path;platform=sys.argv[1];r=P(__file__).resolve().parent
if platform=='windows':roots=[P('D:/Temp/23c1e-windows/rtti-off'),P('D:/Temp/23c1e-windows/eh-off')];cli=[P('D:/Temp/23c1e-windows-cli')]
else:roots=[P('/root/23c1e-linux/rtti-on-build'),P('/root/23c1e-linux/cxxabi0-build'),P('/root/23c1e-linux/cxxabi0-nortti-build')];cli=[P('/root/23c1e-rtti-on-cli'),P('/root/23c1e-cxxabi0-cli'),P('/root/23c1e-cxxabi0-nortti-cli')]
rows=[]
for root in roots:
 if not root.is_dir():continue
 for path in root.rglob('*'):
  if not path.is_file() or path.suffix not in ['.o','.obj','.bc']:continue
  assert path.resolve().is_relative_to(root.resolve()) and not path.is_symlink();rows.append(dict(path=str(path),bytes=path.stat().st_size,sha256=hashlib.sha256(path.read_bytes()).hexdigest()));path.unlink()
for root in cli:
 for path in [*root.glob('*.exe'),*root.glob('.xiao-cache/**/artifact'),*root.glob('.xiao-cache/**/artifact.map')]:
  if not path.is_file():continue
  assert path.resolve().is_relative_to(root.resolve()) and not path.is_symlink();rows.append(dict(path=str(path),bytes=path.stat().st_size,sha256=hashlib.sha256(path.read_bytes()).hexdigest()));path.unlink()
(r/(platform+'-cleanup.json')).write_text(json.dumps(dict(bytes_removed=sum(x['bytes'] for x in rows),records=rows,retained='variant plugins, isolated source/config/build commands, candidate cores, raw logs manifests identities; fixed original source/SDK/plugin untouched'),indent=2)+'\n');print(sum(x['bytes'] for x in rows))

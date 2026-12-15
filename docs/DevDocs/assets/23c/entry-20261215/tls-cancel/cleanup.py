"""Delete only enumerated regenerable executables/cache and ephemeral TLS keys."""
import hashlib,json,os,pathlib,sys
P=pathlib.Path;platform=sys.argv[1];rec=P(__file__).resolve().parent;roots=[P('D:/Temp/23c2b-'+name) for name in ['windows-cli','windows-http-final','windows-server-final']] if platform=='windows' else [P('/root/23c2b-linux-cli'),P('/root/23c2b-linux-tls-blocker')];rows=[]
for root in roots:
 if not root.is_dir():continue
 paths=[*root.glob('*.exe'),*root.glob('*.exe.map'),*root.glob('.xiao-cache/**/artifact'),*root.glob('.xiao-cache/**/artifact.map')]
 for name in ['server-key.pem','untrusted-key.pem','untrusted.pem','server.pem']:
  if (root/name).is_file():paths.append(root/name)
 for path in paths:
  assert path.resolve().is_relative_to(root.resolve()) and not path.is_symlink()
  row=dict(path=str(path),bytes=path.stat().st_size,sha256=hashlib.sha256(path.read_bytes()).hexdigest(),action='remove exact regenerable artifact/test key after evidence capture');rows.append(row);path.unlink()
(rec/(platform+'-cleanup.json')).write_text(json.dumps(dict(records=rows,bytes_removed=sum(r['bytes'] for r in rows),preserved='original SDK core production/fixture archives raw logs identities source and archive-build receipt; no private keys uploaded'),indent=2)+'\n');print('bytes removed',sum(r['bytes'] for r in rows))

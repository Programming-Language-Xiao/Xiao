"""Remove only enumerated regenerable probe archive copies, preserving evidence and originals."""
import hashlib,json,os,pathlib,sys
P=pathlib.Path;platform=sys.argv[1];receipt=P(__file__).resolve().parent/(platform+'-http-1c')
if platform=='windows':
 assert os.name=='nt'
 roots=[P('D:/Temp/23c1c-http')];runtime='xiao_runtime.lib';http='xiao_runtime_http.lib'
else:
 assert os.name!='nt'
 roots=[P('/root/23c1c-http'),P('/root/23c1c-http-timeout'),P('/root/23c1c-http-fixed')];runtime='libxiao_runtime.a';http='libxiao_runtime_http.a'
rows=[];record=receipt/'cleanup.json'
def save():record.write_text(json.dumps(dict(scope='individual base/variant archive copies only; originals, core, cache, source, object, executable and evidence retained',records=rows,bytes_removed=sum(r['bytes'] for r in rows if r['status']=='removed')),indent=2)+'\n')
for root in roots:
 for relative in [P('base')/runtime,P('base/http')/http,P('variant')/runtime,P('variant/http')/http]:
  path=root/relative
  if not path.is_file():continue
  assert path.resolve().is_relative_to(root.resolve()) and not path.is_symlink()
  row=dict(path=str(path),bytes=path.stat().st_size,sha256=hashlib.sha256(path.read_bytes()).hexdigest(),status='pending');rows.append(row);save()
  path.unlink();row['status']='removed';save()
print('bytes_removed='+str(sum(r['bytes'] for r in rows if r['status']=='removed')))

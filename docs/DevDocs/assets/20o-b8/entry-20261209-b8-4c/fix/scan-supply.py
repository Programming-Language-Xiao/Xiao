import importlib.util,pathlib,tomllib,json,zipfile,os,urllib.request,concurrent.futures
root=pathlib.Path.cwd(); out=root/'docs/DevDocs/assets/20o-b8/entry-20261209-b8-4c/fix/supply';out.mkdir(parents=True,exist_ok=True)
spec=importlib.util.spec_from_file_location('supply',root/'docs/DevDocs/assets/20o-b8/entry-20261207-b8-0/probe/supply.py');s=importlib.util.module_from_spec(spec);exec(spec.loader.get_source('supply').replace('index.crates.io-*','*'),s.__dict__)
packages={}
for lock in ['core/rust/Cargo.lock','tests/benchmarks/Cargo.lock']:
 for p in tomllib.loads((root/lock).read_text())['package']:
  if 'source' in p:packages[p['name']+'-'+p['version']]=p
with zipfile.ZipFile(out/'licenses.zip','w') as archive:
 rows={k:s.distribution(p,pathlib.Path(os.environ['USERPROFILE'])/'.cargo/registry',archive) for k,p in sorted(packages.items())}
(out/'licenses.json').write_text(json.dumps(rows,indent=2)+'\n')
def online(item):
 k,p=item;url='https://index.crates.io/'+s.sparse_path(p['name'])
 with urllib.request.urlopen(url,timeout=60) as r:data=r.read()
 hits=[json.loads(line) for line in data.splitlines() if json.loads(line)['vers']==p['version']]
 entry,=hits
 assert entry['cksum']==p['checksum'] and not entry['yanked'],k
 return k,dict(url=url,entry=entry)
with concurrent.futures.ThreadPoolExecutor(max_workers=8) as pool:indices=dict(pool.map(online,packages.items()))
(out/'online-index.json').write_text(json.dumps(indices,indent=2)+'\n')
print('license/index packages',len(rows))

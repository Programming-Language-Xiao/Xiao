"""Fetch exact official SDK in independent ranges, verify GitHub release digest."""
import concurrent.futures
import hashlib
import json
import pathlib
import subprocess
import urllib.request

work = pathlib.Path('/root/23fix-download')
work.mkdir(exist_ok=True)
meta = json.loads(pathlib.Path('/root/llvm23-release.json').read_text())
asset = next(a for a in meta['assets'] if a['name'] == 'LLVM-23.1.7-Linux-X64.tar.zst')
# Resolve once, preserving Range against the release asset host.
request = urllib.request.Request(asset['browser_download_url'], method='HEAD')
url = urllib.request.urlopen(request, timeout=60).url
size = asset['size']
def fetch(i):
    start = size*i//12
    end = size*(i+1)//12-1
    path = work/str(i)
    if path.exists() and path.stat().st_size == end-start+1:
        return
    subprocess.run(['curl','--fail','--silent','--show-error','--retry','3','--max-time','600',
                    '-r',f'{start}-{end}',url,'-o',str(path)],check=True)
    if path.stat().st_size != end-start+1:
        raise RuntimeError('server ignored range')
with concurrent.futures.ThreadPoolExecutor(max_workers=12) as pool:
    list(pool.map(fetch, range(12)))
out = pathlib.Path('/root')/asset['name']
with out.open('wb') as dst:
    for i in range(12):
        with (work/str(i)).open('rb') as src:
            while block := src.read(1024*1024):
                dst.write(block)
digest = hashlib.file_digest(out.open('rb'),'sha256').hexdigest()
assert 'sha256:'+digest == asset['digest'], digest
print(json.dumps(dict(asset=asset['name'],sha256=digest,size=size)),flush=True)

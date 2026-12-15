"""Windows cold then Windows stress then Linux cold/stress. No concurrent builds."""
import json,pathlib,subprocess,time
r=pathlib.Path(__file__).resolve().parent
while True:
 try:
  if json.loads((r/'windows-cold/summary.json').read_text())['complete']:break
 except (OSError,ValueError):pass
 time.sleep(5)
q=subprocess.run(['cmd','/c',str(r/'run-stress-windows.cmd')]);assert q.returncode==0
repo='/mnt/d/project/Xiao/Xiao';base=repo+'/docs/DevDocs/assets/23c/entry-20261215/perf-128-revalidation'
for group in ['cold','stress']:
 command=f'export PATH=/root/23b2-tools/bun-linux-x64:/root/.cargo/bin:$PATH; python3 {base}/measure-128.py --repo {repo} --core /root/23c4a-core --runtime /root/23fix2-http/libxiao_runtime.a --sdk /root/23fix-sdk/LLVM-23.1.7-Linux-X64 --manifest {repo}/core/rust/crates/xiao-codegen-llvm/src/obfuscation/linux.json --work /root/23c3b-{group}-linux --receipt {base}/linux-{group}'
 if group=='stress':command+=' --mode search --search-sources wide-4,wide-16,wide-64,deep-8,deep-24,nested-loops,condition-empty'
 q=subprocess.run(['wsl','-d','Ubuntu-26.04','-u','root','-e','bash','-lc',command]);assert q.returncode==0
(r/'execution.json').write_text(json.dumps(dict(complete=True,release_authorized=False),indent=2)+'\n')

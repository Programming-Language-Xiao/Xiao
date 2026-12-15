"""Wait Windows actual admission result, then bounded Linux builds and admission."""
import json,pathlib,subprocess,time
P=pathlib.Path;r=P(__file__).resolve().parent;repo=r.parents[5]
while True:
 try:
  j=json.loads((r/'windows/rtti-off-candidate.json').read_text())
  if j.get('complete') or j['status']=='not_run':break
 except (OSError,ValueError,KeyError):pass
 time.sleep(5)
lr='/mnt/d/project/Xiao/Xiao';base=lr+'/docs/DevDocs/assets/23c/entry-20261215/rtti-eh';prefix=f'export PATH=/root/23b2-tools/bun-linux-x64:/root/.cargo/bin:$PATH; cd {lr}; '
cmd=prefix+f'python3 {base}/build-linux.py'
result=subprocess.run(['wsl','-d','Ubuntu-26.04','-u','root','-e','bash','-lc',cmd]);print('Linux variants build exit '+str(result.returncode),flush=True)
if result.returncode:raise SystemExit(result.returncode)
matrix=json.loads((r/'linux/build-matrix.json').read_text())
for row in matrix['records']:
 if not row.get('plugin'):continue
 label=row['label'].removesuffix('-build');cmd=prefix+f'python3 {base}/probe-candidate.py --repo {lr} --plugin {row["plugin"]} --label {label} --snapshot /root/23c1e-snapshot --target /root/23fix2-target --work /root/23c1e-{label}-cli --receipt {base}/linux --runtime /root/23fix2-http/libxiao_runtime.a --sdk /root/23fix-sdk/LLVM-23.1.7-Linux-X64 --manifest {lr}/core/rust/crates/xiao-codegen-llvm/src/obfuscation/linux.json'
 result=subprocess.run(['wsl','-d','Ubuntu-26.04','-u','root','-e','bash','-lc',cmd]);print('Linux '+label+' actual CLI exit '+str(result.returncode),flush=True)
(r/'execution.json').write_text(json.dumps(dict(commands_finished=True,release_authorized=False),indent=2)+'\n')

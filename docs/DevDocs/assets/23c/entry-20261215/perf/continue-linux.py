"""Wait for Windows receipt completion, then run Linux with unchanged inputs."""
import json,pathlib,subprocess,time,sys
root=pathlib.Path(__file__).resolve().parent
while True:
 try:
  if json.loads((root/'windows/summary.json').read_text())['complete']:break
 except (OSError,ValueError):pass
 time.sleep(5)
repo_win=root.parents[5]
for seed in ['2','3','4','5']:
 (root/'execution.json').write_text(json.dumps(dict(stage='windows-seed-'+seed,windows_complete=True,release_authorized=False),indent=2)+'\n')
 argv=[sys.executable,str(root/'measure.py'),'--repo',str(repo_win),'--core','D:/Temp/23c1c-core.exe','--runtime',str(repo_win/'core/rust/target/release/xiao_runtime.lib'),'--sdk','D:/LLVM23-full/clang+llvm-23.1.7-x86_64-pc-windows-msvc','--manifest',str(repo_win/'core/rust/crates/xiao-codegen-llvm/src/obfuscation/windows.json'),'--work','D:/Temp/23c3a-windows-seed-'+seed,'--receipt',str(root/('windows-seed-'+seed)),'--mode','search','--seed',seed,'--search-sources','condition-no-else']
 result=subprocess.run(argv)
 if result.returncode:raise SystemExit(result.returncode)
(root/'execution.json').write_text(json.dumps(dict(stage='linux',windows_complete=True,release_authorized=False),indent=2)+'\n')
repo='/mnt/d/project/Xiao/Xiao';base=repo+'/docs/DevDocs/assets/23c/entry-20261215/perf'
command=f'export PATH=/root/23b2-tools/bun-linux-x64:/root/.cargo/bin:$PATH; python3 {base}/measure.py --repo {repo} --core /root/23c1c-core --runtime /root/23fix2-http/libxiao_runtime.a --sdk /root/23fix-sdk/LLVM-23.1.7-Linux-X64 --manifest {repo}/core/rust/crates/xiao-codegen-llvm/src/obfuscation/linux.json --work /root/23c3a-linux --receipt {base}/linux'
result=subprocess.run(['wsl','-d','Ubuntu-26.04','-u','root','-e','bash','-lc',command])
if result.returncode:raise SystemExit(result.returncode)
for seed in ['2','3','4','5']:
 command=f'export PATH=/root/23b2-tools/bun-linux-x64:/root/.cargo/bin:$PATH; python3 {base}/measure.py --repo {repo} --core /root/23c1c-core --runtime /root/23fix2-http/libxiao_runtime.a --sdk /root/23fix-sdk/LLVM-23.1.7-Linux-X64 --manifest {repo}/core/rust/crates/xiao-codegen-llvm/src/obfuscation/linux.json --work /root/23c3a-linux-seed-{seed} --receipt {base}/linux-seed-{seed} --mode search --seed {seed} --search-sources condition-no-else'
 result=subprocess.run(['wsl','-d','Ubuntu-26.04','-u','root','-e','bash','-lc',command])
 if result.returncode:raise SystemExit(result.returncode)
(root/'execution.json').write_text(json.dumps(dict(stage='finished' if result.returncode==0 else 'linux-failed',exit=result.returncode,windows_complete=True,release_authorized=False),indent=2)+'\n');raise SystemExit(result.returncode)

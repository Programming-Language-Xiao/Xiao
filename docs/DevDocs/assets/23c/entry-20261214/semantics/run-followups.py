"""Wait for Windows full matrix, then run minimal investigation and WSL serially.

No build process is started while the preceding matrix is incomplete.
"""
import json,pathlib,subprocess,sys,time
P=pathlib.Path;root=P(__file__).resolve().parent;repo=root.parents[5];progress=root/'execution.json'
def checkpoint(stage,**extra):
 progress.write_text(json.dumps(dict(stage=stage,updated=time.time(),release_authorized=False,**extra),indent=2)+'\n');print(stage,flush=True)
checkpoint('waiting-windows-full')
while True:
 summary=root/'windows-full/summary.json'
 try:
  if summary.exists() and json.loads(summary.read_text())['complete']:break
 except ValueError:pass
 time.sleep(5)
probe=root/'probe-semantics.py'
checkpoint('windows-minimal')
cmd=[sys.executable,str(probe),'--repo',str(repo),'--core','D:/Temp/23c1c-core.exe','--runtime',str(repo/'core/rust/target/release/xiao_runtime.lib'),'--sdk','D:/LLVM23-full/clang+llvm-23.1.7-x86_64-pc-windows-msvc','--manifest',str(repo/'core/rust/crates/xiao-codegen-llvm/src/obfuscation/windows.json'),'--work','D:/Temp/23c2a-windows-minimal','--receipt',str(root/'windows-minimal'),'--sources','sub-iterator,arithmetic-iterator,condition,static-loop','--levels','0','--masks','0,1,7']
r=subprocess.run(cmd)
if r.returncode:checkpoint('windows-minimal-runner-failed',exit=r.returncode);sys.exit(r.returncode)
linuxrepo='/mnt/d/project/Xiao/Xiao';linuxroot=linuxrepo+'/docs/DevDocs/assets/23c/entry-20261214/semantics';linuxprobe=linuxroot+'/probe-semantics.py'
for stage,names,levels,masks,work,receipt in [
 ('linux-full','arithmetic-iterator,control,denied,error,method','0,1,2,3','0,1,2,3,4,5,6,7','/root/23c2a-linux-full','linux-full'),
 ('linux-minimal','sub-iterator,arithmetic-iterator,condition,static-loop','0','0,1,7','/root/23c2a-linux-minimal','linux-minimal'),
 ('linux-investigation','sub-minimal,arithmetic','0','0,1,7','/root/23c2a-linux-investigation','linux-investigation'),
]:
 checkpoint(stage)
 command=f'export PATH=/root/23b2-tools/bun-linux-x64:/root/.cargo/bin:$PATH; python3 {linuxprobe} --repo {linuxrepo} --core /root/23c1c-core --runtime /root/23fix2-http/libxiao_runtime.a --sdk /root/23fix-sdk/LLVM-23.1.7-Linux-X64 --manifest {linuxrepo}/core/rust/crates/xiao-codegen-llvm/src/obfuscation/linux.json --work {work} --receipt {linuxroot}/{receipt} --sources {names} --levels {levels} --masks {masks}'
 r=subprocess.run(['wsl','-d','Ubuntu-26.04','-u','root','-e','bash','-lc',command])
 if r.returncode:checkpoint(stage+'-runner-failed',exit=r.returncode);sys.exit(r.returncode)
checkpoint('all-matrices-executed')

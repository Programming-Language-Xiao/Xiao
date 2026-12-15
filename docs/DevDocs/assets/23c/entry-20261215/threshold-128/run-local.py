"""Serial post-measurement Windows checks then WSL build/probes/checks."""
import json,os,pathlib,subprocess,sys,time
P=pathlib.Path;root=P(__file__).resolve().parent;repo=root.parents[5];runner=repo/'docs/DevDocs/assets/23c/entry-20261214/r4/run-1c-command.py'
while True:
 try:
  if json.loads((root/'windows/measured/summary.json').read_text())['complete']:break
 except (ValueError,OSError):pass
 time.sleep(5)
env=os.environ.copy();env.update(CARGO_BUILD_JOBS='2',RUST_TEST_THREADS='2')
def run(label,cmd):
 r=subprocess.run([sys.executable,str(runner),str(root/'windows'),label,*cmd],cwd=repo,env=env)
 if r.returncode:print(label+' failed; continue independent checks',flush=True)
sdk='D:/LLVM23-full/clang+llvm-23.1.7-x86_64-pc-windows-msvc';mf=str(repo/'core/rust/crates/xiao-codegen-llvm/src/obfuscation/windows.json');runtime=str(repo/'core/rust/target/release/xiao_runtime.lib')
run('cache-check',[sys.executable,str(root/'cache-check.py'),'--repo',str(repo),'--core','D:/Temp/23c4a-core.exe','--runtime',runtime,'--manifest',mf,'--work','D:/Temp/23c4a-win-cache','--receipt',str(root/'windows/cache')])
run('quick',[sys.executable,str(root/'probe-quick.py'),'--core','D:/Temp/23c4a-core.exe','--runtime',runtime,'--sdk',sdk,'--manifest',mf,'--work','D:/Temp/23c4a-win-quick','--summary',str(root/'windows/quick.json'),'--quick'])
env.pop('CARGO_PROFILE_DEV_OPT_LEVEL',None)
for label,cmd in [('rust-libraries',['cargo','test','--locked','--manifest-path','core/rust/Cargo.toml','--workspace','--lib','-j','2']),('clippy',['cargo','clippy','--locked','--manifest-path','core/rust/Cargo.toml','-p','xiao-codegen-llvm','-p','xiao-driver','--all-targets','-j','2','--','-D','warnings']),('fmt',['cargo','fmt','--manifest-path','core/rust/Cargo.toml','--all','--check']),('ts-typecheck',['bunx','tsc','--noEmit','-p','tsconfig.json']),('ts-tests',['bun','test'])]:run(label,cmd)
linuxrepo='/mnt/d/project/Xiao/Xiao';lr=linuxrepo+'/docs/DevDocs/assets/23c/entry-20261215/threshold-128';runr=linuxrepo+'/docs/DevDocs/assets/23c/entry-20261214/r4/run-1c-command.py'
prefix=f'export PATH=/root/23b2-tools/bun-linux-x64:/root/.cargo/bin:$PATH; export CARGO_TARGET_DIR=/root/23fix2-target CARGO_BUILD_JOBS=2 RUST_TEST_THREADS=2; cd {linuxrepo}; '
commands=[f'export CARGO_PROFILE_DEV_OPT_LEVEL=1; python3 {runr} {lr}/linux core-build cargo build --locked --manifest-path core/rust/Cargo.toml -p xiao-driver --bin xiao-core -j 2',f'cp /root/23fix2-target/debug/xiao-core /root/23c4a-core; python3 docs/DevDocs/assets/23c/entry-20261215/perf/measure.py --repo {linuxrepo} --core /root/23c4a-core --runtime /root/23fix2-http/libxiao_runtime.a --sdk /root/23fix-sdk/LLVM-23.1.7-Linux-X64 --manifest {linuxrepo}/core/rust/crates/xiao-codegen-llvm/src/obfuscation/linux.json --work /root/23c4a-linux-measure --receipt {lr}/linux/measured --mode search --search-sources condition-no-else,sub-iterator,arithmetic-iterator,control',f'python3 {runr} {lr}/linux cache-check python3 {lr}/cache-check.py --repo {linuxrepo} --core /root/23c4a-core --runtime /root/23fix2-http/libxiao_runtime.a --manifest {linuxrepo}/core/rust/crates/xiao-codegen-llvm/src/obfuscation/linux.json --work /root/23c4a-linux-cache --receipt {lr}/linux/cache',f'python3 {runr} {lr}/linux quick python3 {lr}/probe-quick.py --core /root/23c4a-core --runtime /root/23fix2-http/libxiao_runtime.a --sdk /root/23fix-sdk/LLVM-23.1.7-Linux-X64 --manifest {linuxrepo}/core/rust/crates/xiao-codegen-llvm/src/obfuscation/linux.json --work /root/23c4a-linux-quick --summary {lr}/linux/quick.json --quick',f'python3 {runr} {lr}/linux rust-libraries cargo test --locked --manifest-path core/rust/Cargo.toml --workspace --lib -j 2',f'python3 {runr} {lr}/linux clippy cargo clippy --locked --manifest-path core/rust/Cargo.toml -p xiao-codegen-llvm -p xiao-driver --all-targets -j 2 -- -D warnings']
for cmd in commands:
 r=subprocess.run(['wsl','-d','Ubuntu-26.04','-u','root','-e','bash','-lc',prefix+cmd]);print('WSL command exit '+str(r.returncode),flush=True)
(root/'execution.json').write_text(json.dumps(dict(status='commands_finished_review_required',release_authorized=False),indent=2)+'\n')

"""Windows actual HTTP first, then Windows supplemental tests, WSL fixture and probes."""
import json,os,pathlib,subprocess,sys,time
P=pathlib.Path;r=P(__file__).resolve().parent;repo=r.parents[5];runner=repo/'docs/DevDocs/assets/23c/entry-20261214/r4/run-1c-command.py'
while True:
 try:
  if json.loads((r/'windows-server/summary.json').read_text())['complete']:break
 except (ValueError,OSError):pass
 time.sleep(5)
env=os.environ.copy();env.update(CARGO_BUILD_JOBS='2',RUST_TEST_THREADS='1',CMAKE_GENERATOR='Ninja')
for name in ['http::client::tests::b8_1_http_client','http::server::tests::b8_2_http_server']:
 result=subprocess.run([sys.executable,str(runner),str(r/'windows-internal'),name.split('::')[-1],'cargo','test','--locked','--offline','--manifest-path','core/rust/Cargo.toml','-p','xiao-runtime-http','--lib','-j','2',name,'--','--exact','--nocapture','--test-threads=1'],cwd=repo,env=env);print('Windows internal '+name+' exit '+str(result.returncode),flush=True)
lr='/mnt/d/project/Xiao/Xiao';base=lr+'/docs/DevDocs/assets/23c/entry-20261215/tls-cancel';prefix=f'export PATH=/root/23b2-tools/bun-linux-x64:/root/.cargo/bin:$PATH; export CARGO_BUILD_JOBS=2 RUST_TEST_THREADS=1; cd {lr}; '
commands=[f'export XIAO_LLVM_AR=/root/23fix-sdk/LLVM-23.1.7-Linux-X64/bin/llvm-ar XIAO_LLVM_NM=/root/23fix-sdk/LLVM-23.1.7-Linux-X64/bin/llvm-nm; python3 tools/gates/b8-runtime-archives.py --target x86_64-unknown-linux-gnu --fixture --target-dir /root/b84d/target-fixture --output-dir /root/23c2b-fixture-linux > {base}/linux-fixture-build.log 2>&1',f'python3 {base}/probe.py --skip-https --repo {lr} --core /root/23c4a-core --runtime /root/23c2b-fixture-linux/libxiao_runtime.a --sdk /root/23fix-sdk/LLVM-23.1.7-Linux-X64 --manifest {lr}/core/rust/crates/xiao-codegen-llvm/src/obfuscation/linux.json --work /root/23c2b-linux-cli --receipt {base}/linux-http > {base}/linux-http-command.log 2>&1']
for command in commands:
 result=subprocess.run(['wsl','-d','Ubuntu-26.04','-u','root','-e','bash','-lc',prefix+command]);print('WSL command exit '+str(result.returncode),flush=True)
 if result.returncode:raise SystemExit(result.returncode)
for name in ['http::client::tests::b8_1_http_client','http::server::tests::b8_2_http_server']:
 command=f'export CARGO_TARGET_DIR=/root/23fix2-target; python3 {lr}/docs/DevDocs/assets/23c/entry-20261214/r4/run-1c-command.py {base}/linux-internal {name.split("::")[-1]} cargo test --locked --offline --manifest-path core/rust/Cargo.toml -p xiao-runtime-http --lib -j 2 {name} -- --exact --nocapture --test-threads=1'
 result=subprocess.run(['wsl','-d','Ubuntu-26.04','-u','root','-e','bash','-lc',prefix+command]);print('WSL internal exit '+str(result.returncode),flush=True)
(r/'execution.json').write_text(json.dumps(dict(commands_finished=True,release_authorized=False),indent=2)+'\n')

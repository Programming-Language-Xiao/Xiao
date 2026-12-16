"""Serial WSL actual CLI and existing Rust capability regressions."""
import json,pathlib,subprocess,time
r=pathlib.Path(__file__).resolve().parent;out=r/'checks';out.mkdir(exist_ok=True);repo='/mnt/d/project/Xiao/Xiao';base=repo+'/docs/DevDocs/assets/23c/entry-20261215/tls-cancel/crypto-cli';prefix='export PATH=/root/23b2-tools/bun-linux-x64:/root/.cargo/bin:$PATH; export CARGO_BUILD_JOBS=2 CARGO_TARGET_DIR=/root/23fix2-target; cd '+repo+'; ';rows=[]
commands=[('linux-capabilities','python3 '+base+'/probe-capabilities.py --repo '+repo+' --core /root/23c4a-core --runtime /root/23c2b-fixture-linux/libxiao_runtime.a --manifest core/rust/crates/xiao-codegen-llvm/src/obfuscation/linux.json --work /root/23ctls-cap-linuxcaps --receipt '+base+'/linux-capabilities'),('rust-intrinsics','cargo test --offline --locked --manifest-path core/rust/Cargo.toml -p xiao-intrinsics --lib -j 2 capability'),('rust-native-metadata','cargo test --offline --locked --manifest-path core/rust/Cargo.toml -p xiao-codegen-llvm --lib -j 2 native_metadata'),('rust-vm-capabilities','cargo test --offline --locked --manifest-path core/rust/Cargo.toml -p xiao-vm --lib -j 2 capability')]
for name,command in commands:
 start=time.monotonic()
 with (out/(name+'.log')).open('wb') as log:
  try:
   p=subprocess.run(['wsl','-d','Ubuntu-26.04','-u','root','-e','bash','-lc',prefix+command],stdout=log,stderr=subprocess.STDOUT,timeout=600);code=p.returncode
  except subprocess.TimeoutExpired:code='timeout'
 rows.append(dict(name=name,command=command,exit=code,seconds=time.monotonic()-start));(out/'linux-checks.json').write_text(json.dumps(rows,indent=2)+'\n')

import pathlib,os,subprocess,json
root=pathlib.Path.cwd();out=root/'docs/DevDocs/assets/20o-b8/entry-20261209-b8-4c';tool=pathlib.Path(os.environ['TEMP'])/'b8-4c-audit-tool/bin/cargo-audit.exe'
import time
while not tool.exists():
 if (out/'logs/audit-install.exit').exists():raise SystemExit('audit installation failed')
 time.sleep(5)
for name,lock in [('core','core/rust/Cargo.lock'),('benchmarks','tests/benchmarks/Cargo.lock')]:
 with (out/f'logs/rustsec-{name}.stdout.log').open('wb') as a,(out/f'logs/rustsec-{name}.stderr.log').open('wb') as b:
  result=subprocess.run([str(tool),'audit','--file',lock,'--json'],stdout=a,stderr=b,timeout=600)
 (out/f'logs/rustsec-{name}.exit').write_text(str(result.returncode)+'\n')

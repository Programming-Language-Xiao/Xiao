"""Query host Rust staticlib link closure for the probe, preserve raw response."""
import pathlib
import re
import shlex
import subprocess
import sys

work=pathlib.Path(sys.argv[1]);out=pathlib.Path(sys.argv[2]);work.mkdir(parents=True,exist_ok=True)
src=work/'native-libs.rs';src.write_text('pub fn probe() {}\n')
r=subprocess.run(['rustc','--crate-type=staticlib','--print=native-static-libs','--crate-name',
                  'probe_native_libs',str(src),'-o',str(work/'native-libs.a')],capture_output=True,check=True)
(out/'native-libs.stderr.txt').write_bytes(r.stderr)
m=re.search(r'native-static-libs:\s*([^\r\n]+)',r.stderr.decode())
if not m: raise SystemExit('no Rust native-static-libs identity')
libs=shlex.split(m.group(1))
(out/'native-libs.args.txt').write_text(''.join(lib+'\n' for lib in libs))

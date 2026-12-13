"""Exercise the actual optional RTTI argument under nounset and POSIX mode."""
import json
import pathlib
import subprocess

root=pathlib.Path(__file__).resolve().parent
bash='D:/Program Dev/Git/bin/bash.exe'
source=(root/'prepare-macos.sh').read_text()
fragment=source[source.index("rtti_flag=''"):source.index('cmake --build')]
fragment=fragment.replace('$("$sdk/bin/llvm-config" --has-rtti)','$RTTI_TEST')
prefix='''set -euo pipefail
sdk='/tmp/sdk path'
src='/tmp/source path'
FIX2_WORK='/tmp/work path'
function cmake { printf '<%s>\\n' "$@"; }
'''
checks=[]
for mode in ['YES','NO']:
    r=subprocess.run([bash,'--posix','-c',prefix+'RTTI_TEST='+mode+'\n'+fragment],
                     capture_output=True,text=True)
    assert r.returncode==0,(mode,r.stderr)
    assert '<>' not in r.stdout
    assert ('<-DCMAKE_CXX_FLAGS=-fno-rtti>' in r.stdout)==(mode=='NO')
    assert '<-DLLVM_DIR=/tmp/sdk path/lib/cmake/llvm>' in r.stdout
    checks.append(dict(rtti=mode,exit=r.returncode,stdout=r.stdout,stderr=r.stderr))
r=subprocess.run([bash,'--posix','-n',str(root/'prepare-macos.sh')],capture_output=True,text=True)
assert r.returncode==0,r.stderr
record=dict(reported_run='49101437958',shell=subprocess.check_output([bash,'--version'],text=True).splitlines()[0],
    mode='bash --posix, set -euo pipefail; actual source fragment with mocked cmake and RTTI query',
    checks=checks,syntax_exit=r.returncode,
    limitation='local Bash is not macOS Bash 3.2; remote rerun pending')
(root/'bash32-rtti-validation.json').write_text(json.dumps(record,indent=2))
print('RTTI YES/NO argument expansion, spaced paths and POSIX-mode syntax passed')

import hashlib
import json
import os
import pathlib
import platform
import subprocess

out=pathlib.Path(os.environ['FIX2_RECEIPT']);out.mkdir(parents=True,exist_ok=True)
sdk=pathlib.Path(os.environ['FIX2_SDK']); plugin=pathlib.Path(os.environ['FIX2_PLUGIN'])
files=[sdk/'bin'/n for n in ['opt','clang','llvm-config','llvm-as','llc']]+[plugin,
    sdk/'lib/cmake/llvm/LLVMConfig.cmake']
identity=dict(platform=platform.platform(),architecture=platform.machine(),files=[
    dict(path=str(p.resolve()),sha256=hashlib.file_digest(p.open('rb'),'sha256').hexdigest()) for p in files])
commands=[['git','rev-parse','HEAD'],['rustc','-vV'],
          [str(sdk/'bin/llvm-config'),'--version','--host-target','--cxxflags','--shared-mode']]
commands.append(['otool','-L',str(plugin)] if platform.system()=='Darwin' else ['ldd',str(plugin)])
identity['commands']=[]
for args in commands:
    r=subprocess.run(args,capture_output=True,timeout=60)
    identity['commands'].append(dict(argv=args,exit=r.returncode,stdout_hex=r.stdout.hex(),stderr_hex=r.stderr.hex()))
(out/'host-identity.json').write_text(json.dumps(identity,indent=2))

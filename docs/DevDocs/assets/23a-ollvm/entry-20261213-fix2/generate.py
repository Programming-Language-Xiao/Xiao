"""Generate host Xiao IR via unchanged framed core API; reject any build error."""
import argparse
import hashlib
import json
import pathlib
import platform
import struct
import subprocess

def frame(obj):
    payload=json.dumps(obj).encode()
    return struct.pack('>Q',len(payload))+payload

def main():
    p=argparse.ArgumentParser()
    for name in ['core','runtime','llvm','work','out']:
        p.add_argument('--'+name,required=True)
    p.add_argument('--fixtures',help='explicit additional probe suite JSON')
    a=p.parse_args(); work=pathlib.Path(a.work).resolve(); work.mkdir(parents=True,exist_ok=True)
    out=pathlib.Path(a.out).resolve(); out.mkdir(parents=True,exist_ok=True)
    llvm=pathlib.Path(a.llvm).resolve()
    mac=platform.system()=='Darwin'
    target=dict(triple='aarch64-apple-darwin' if mac else 'x86_64-unknown-linux-gnu',
                pointer_width=64,endian='little',object_format='macho' if mac else 'elf')
    fixtures={
        'control':('def choose(bool flag) -> int\n    if flag\n        return 1\n    return 0\n\nvalue = 0\nwhile value < 4\n    print(choose(value > 1))\n    value = value + 1\n',127,'0\n0\n1\n1\n',0,None),
        'denied':('print("must-not-print")\n',0,'',3,'X06-RUNTIME-026'),
        'error':('value = 0\nprint(10 // value)\n',127,'',3,'X06-RUNTIME-013'),
    }
    if a.fixtures:
        fixtures=json.loads(pathlib.Path(a.fixtures).read_text(encoding='utf8'))
    records=[]; failed=False
    for name,(source,caps,stdout,exitcode,errorcode) in fixtures.items():
        (out/(name+'.xiao')).write_text(source,encoding='utf8')
        request=dict(type='build',request_id=name,protocol_version=1,core_version=1,
            language_version='0.1.0',runtime_version='0.1.0',locale='en-US',target=target,
            optimization=dict(level=0,debug=False,diagnostics=None),capabilities=caps,
            source=dict(module='main',path=str(out/(name+'.xiao')),text=source),
            output=str(work/name),llvm_ir_output=str(work/(name+'.ll')),
            toolchain=dict(clang=str(llvm/'clang'),llvm_as=str(llvm/'llvm-as'),llc=str(llvm/'llc'),
                runtime_library=str(pathlib.Path(a.runtime).resolve()),native_static_libraries=[],
                rustc='rustc',versions=dict(clang='23.1.7',llvm_as='23.1.7',llc='23.1.7')))
        r=subprocess.run([a.core],input=frame(dict(type='hello',request_id='hello',protocol_version=1,
            core_version=1))+frame(request),capture_output=True,timeout=180)
        data=r.stdout; responses=[]
        while data:
            if len(data)<8: raise RuntimeError('truncated frame')
            n=struct.unpack('>Q',data[:8])[0]
            responses.append(json.loads(data[8:8+n])); data=data[8+n:]
        row=dict(request=request,exit=r.returncode,responses=responses,stderr_hex=r.stderr.hex())
        if r.returncode or not responses or responses[-1]['type']!='result' or not (work/name).is_file():
            row['status']='build-blocked'; failed=True
        else:
            result=subprocess.run([str(work/name)],capture_output=True,timeout=30)
            row['run']=dict(exit=result.returncode,stdout_hex=result.stdout.hex(),stderr_hex=result.stderr.hex())
            row['golden_equal']=(result.returncode==exitcode and result.stdout==stdout.encode() and
                ((errorcode.encode() in result.stderr) if errorcode else result.stderr==b''))
            failed |= not row['golden_equal']
            row['ir_sha256']=hashlib.file_digest((work/(name+'.ll')).open('rb'),'sha256').hexdigest()
        records.append(row)
        (out/'generation.json').write_text(json.dumps(records,ensure_ascii=False,indent=2),encoding='utf8')
    identity={key:dict(path=str(pathlib.Path(value).resolve()),sha256=hashlib.file_digest(open(value,'rb'),'sha256').hexdigest())
              for key,value in [('core',a.core),('runtime',a.runtime)]}
    (out/'xiao-identity.json').write_text(json.dumps(identity,indent=2),encoding='utf8')
    if failed: raise SystemExit('real Xiao generation/golden failed; no obfuscated fallback')

if __name__=='__main__': main()

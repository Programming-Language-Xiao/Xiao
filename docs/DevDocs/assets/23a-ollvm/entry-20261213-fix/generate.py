"""Exercise existing framed core build API, export real IR, never modify product."""
import json
import pathlib
import struct
import subprocess

ROOT = pathlib.Path(__file__).resolve().parents[5]
OUT = pathlib.Path(__file__).resolve().parent
WORK = pathlib.Path('D:/Temp/xiao-23a-fix/real')
LLVM = pathlib.Path('D:/LLVM23-full/clang+llvm-23.1.7-x86_64-pc-windows-msvc/bin')

def frame(obj):
    b = json.dumps(obj).encode()
    return struct.pack('>Q', len(b)) + b

if __name__ == '__main__':
    WORK.mkdir(parents=True, exist_ok=True)
    fixtures = {
        'control': ('def choose(bool flag) -> int\n    if flag\n        return 1\n    return 0\n\nvalue = 0\nwhile value < 4\n    print(choose(value > 1))\n    value = value + 1\n', 127),
        'denied': ('print("must-not-print")\n', 0),
        'error': ('value = 0\nprint(10 // value)\n', 127),
    }
    records = []
    for name, (source, capabilities) in fixtures.items():
        (OUT/(name+'.xiao')).write_text(source, encoding='utf8')
        request = dict(type='build', request_id=name, protocol_version=1, core_version=1,
            language_version='0.1.0', runtime_version='0.1.0', locale='en-US',
            target=dict(triple='x86_64-pc-windows-msvc', pointer_width=64, endian='little', object_format='coff'),
            optimization=dict(level=0, debug=False, diagnostics=None), capabilities=capabilities,
            source=dict(module='main', path=str(OUT/(name+'.xiao')), text=source),
            output=str(WORK/(name+'.exe')), llvm_ir_output=str(WORK/(name+'.ll')),
            toolchain=dict(clang=str(LLVM/'clang.exe'), llvm_as=str(LLVM/'llvm-as.exe'),
                llc=str(LLVM/'llc.exe'), runtime_library=str(ROOT/'core/rust/target/debug/xiao_runtime.lib'),
                native_static_libraries=['-lkernel32','-lntdll','-luserenv','-lws2_32','-ldbghelp'],
                versions=dict(clang='23.1.7',llvm_as='23.1.7',llc='23.1.7')))
        hello = dict(type='hello',request_id='hello',protocol_version=1,core_version=1)
        p = subprocess.run([str(ROOT/'core/rust/target/debug/xiao-core.exe')],
            input=frame(hello)+frame(request), capture_output=True, timeout=120)
        responses = []
        data = p.stdout
        while len(data) >= 8:
            n = struct.unpack('>Q',data[:8])[0]
            responses.append(json.loads(data[8:8+n])); data=data[8+n:]
        records.append(dict(request=request,exit=p.returncode,responses=responses,
                            stderr=p.stderr.decode(errors='replace')))
    (OUT/'real-generation.json').write_text(json.dumps(records,ensure_ascii=False,indent=2),encoding='utf8')

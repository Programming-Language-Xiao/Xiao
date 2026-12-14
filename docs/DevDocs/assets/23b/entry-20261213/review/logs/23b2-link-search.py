"""Harmless temporary linker fixtures: compare actual pinned lld search to binder policy."""
import json
import pathlib
import subprocess
import tempfile

ld = '/root/23fix-sdk/LLVM-23.1.7-Linux-X64/bin/ld.lld'
clang = '/root/23fix-sdk/LLVM-23.1.7-Linux-X64/bin/clang'
def run(args):
    result = subprocess.run(args, check=True, capture_output=True, text=True)
    return result.stdout + result.stderr
with tempfile.TemporaryDirectory(prefix='23b-review-link-') as tmp:
    root = pathlib.Path(tmp)
    a, b = root/'a', root/'b'
    a.mkdir(); b.mkdir()
    source = root/'item.c'
    source.write_text('int review_symbol(void) { return 1; }\n')
    run([clang,'-c',str(source),'-o',str(root/'item.o')])
    ar = '/root/23fix-sdk/LLVM-23.1.7-Linux-X64/bin/llvm-ar'
    run([ar,'rcs',str(a/'libreview.a'),str(root/'item.o')])
    run([ld,'-shared',str(root/'item.o'),'-o',str(b/'libreview.so')])
    script = root/'script.so'
    script.write_text('GROUP ( -lreview )\n')
    trace=run([ld,'-shared','--trace','-u','review_symbol',str(script),'-L'+str(a),'-L'+str(b),'-o',str(root/'out.so')])
    # inputs::resolve_library searches all .so paths before looking for any .a.
    expected = b/'libreview.so'
    print(json.dumps({'case':'script -l per-directory vs global-format priority','binder_would_select':str(expected),'actual_lld_trace':trace,'mismatch':str(a/'libreview.a') in trace and str(expected) not in trace}))

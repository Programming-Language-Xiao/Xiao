import pathlib,subprocess,json,time
out=pathlib.Path('docs/DevDocs/assets/23a-ollvm/entry-20261213'); llvm='D:/LLVM23-full/clang+llvm-23.1.7-x86_64-pc-windows-msvc/bin/'
sample='''; Standalone feasibility fixture; not a Xiao Runtime capability implementation.
@msg = private constant [7 x i8] c"23A OK\\00"
declare i32 @puts(ptr)
define i32 @calc(i32 %x) {
entry:
 %a = add i32 %x, 7
 %c = icmp sgt i32 %a, 10
 br i1 %c, label %yes, label %no
yes:
 %b = xor i32 %a, 3
 ret i32 %b
no:
 %d = sub i32 %a, 2
 ret i32 %d
}
define i32 @main() {
entry:
 %v = call i32 @calc(i32 9)
 %p = call i32 @puts(ptr @msg)
 %e = sub i32 %v, 19
 ret i32 %e
}
'''
(out/'sample.ll').write_text(sample)
records=[]
def run(args):
 t=time.perf_counter(); p=subprocess.run(args,capture_output=True,text=True,errors='replace'); r=dict(argv=args,exit=p.returncode,stdout=p.stdout,stderr=p.stderr,seconds=time.perf_counter()-t);records.append(r);return r
run([llvm+'opt.exe','-load-pass-plugin=D:/Temp/xiao-23a/build-win/Obfuscator.dll','-passes=obfuscation','-S',str(out/'sample.ll'),'-o',str(out/'should-not-exist.ll')])
run([llvm+'llc.exe','-load-pass-plugin=D:/Temp/xiao-23a/build-win/Obfuscator.dll',str(out/'sample.ll'),'-o',str(out/'should-not-exist.s')])
for level in range(4):
 run([llvm+'opt.exe',f'-passes=default<O{level}>','-S',str(out/'sample.ll'),'-o',str(out/f'baseline-o{level}.ll')])
# Actual Xiao-generated IR: verify only; its historical Runtime is not linked.
source=pathlib.Path('docs/DevDocs/assets/20o-b3/entry-20261127-b3-4/logs/1b/llvm/control-26-o0.ll')
run([llvm+'llvm-as.exe',str(source),'-o','D:/Temp/xiao-23a/xiao-control.bc'])
(out/'windows-load-baseline.json').write_text(json.dumps(records,ensure_ascii=False,indent=2),encoding='utf8')

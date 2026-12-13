import pathlib,subprocess,json,time,hashlib,re
out=pathlib.Path(__file__).resolve().parent
records=[]
def run(cmd):
 t=time.perf_counter();p=subprocess.run(cmd,capture_output=True,text=True,errors='replace');r=dict(argv=cmd,exit=p.returncode,stdout=p.stdout,stderr=p.stderr,seconds=time.perf_counter()-t);records.append(r);return r
plugin='/root/xiao-23a-build/Obfuscator.so'
for tool in ['opt-21','clang-21','llc-21','llvm-config-21']: run([tool,'--version'])
run(['llvm-config-21','--cmakedir'])
if pathlib.Path(plugin).exists():
 stats=[]
 specs={'fla':'flattening(minBlocks=2)','bcf':'bcf(prob=100,loop=1)','sub':'substitution(loop=1)','all':'substitution(loop=1),bcf(prob=100,loop=1),flattening(minBlocks=2)'}
 for name,spec in {'baseline':None,**specs}.items():
  ir=out/('linux-'+name+'.ll')
  if spec:
   cmd=['opt-21','-load-pass-plugin='+plugin,'-passes=obfuscation','-obf-all='+spec,'-obf-seed=1','-obf-deterministic','-obf-verify','-S',str(out/'sample.ll'),'-o',str(ir)]
   if run(cmd)['exit']: continue
   again=out/('linux-'+name+'-repeat.ll');run(cmd[:-1]+[str(again)])
   stats.append(dict(name=name,bytes=ir.stat().st_size,instructions=len(re.findall(r'^  ',ir.read_text(),re.M)),branches=len(re.findall(r'\bbr ',ir.read_text())),switches=ir.read_text().count('switch '),repeat_equal=ir.read_bytes()==again.read_bytes()))
  else: ir=out/'sample.ll'
  for level in range(4):
   exe=pathlib.Path('/root')/('xiao-23a-'+name+'-'+str(level))
   if run(['clang-21','-O'+str(level),str(ir),'-o',str(exe)])['exit']==0: run([str(exe)])
 (out/'linux-statistics.json').write_text(json.dumps(stats,indent=2))
 run(['llc-21','-load-pass-plugin='+plugin,str(out/'sample.ll'),'-o','/root/xiao-23a-llc.s'])
else: records.append({'blocked':'no plugin produced; obfuscated semantic comparison unavailable'})
run(['opt-21','-load-pass-plugin=/root/missing-23a.so','-passes=obfuscation','-S',str(out/'sample.ll'),'-o',str(out/'linux-missing-output.ll')])
(out/'linux-probes.json').write_text(json.dumps(records,ensure_ascii=False,indent=2))

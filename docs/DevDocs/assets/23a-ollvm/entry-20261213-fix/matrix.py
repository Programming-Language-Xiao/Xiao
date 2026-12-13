"""Isolated LLVM23 probe: verify -> optimize -> obfuscate/verify -> backend -> link.

All executables are disposable probe outputs, never product publications.
Nonzero stage aborts that row. Raw streams are recorded as hex, not normalized.
"""
import argparse
import hashlib
import itertools
import json
import pathlib
import re
import subprocess
import time

def sha(p):
    return hashlib.file_digest(p.open('rb'), 'sha256').hexdigest()

def counts(text):
    return dict(bytes=len(text.encode()), blocks=len(re.findall(r'^[\w.]+:',text,re.M)),
                branches=len(re.findall(r'^\s+br ',text,re.M)), switches=text.count('switch '),
                arithmetic=len(re.findall(r' = (?:add|sub|xor|and|or|mul) ',text)))

def main():
    p=argparse.ArgumentParser()
    p.add_argument('--opt',required=True); p.add_argument('--clang',required=True)
    p.add_argument('--plugin',required=True); p.add_argument('--objdump',required=True)
    p.add_argument('--work',required=True); p.add_argument('--out',required=True)
    p.add_argument('--input',action='append',required=True,help='name=IR path')
    p.add_argument('--link-arg',action='append',default=[])
    a=p.parse_args(); work=pathlib.Path(a.work); work.mkdir(parents=True,exist_ok=True)
    out=pathlib.Path(a.out); out.mkdir(parents=True,exist_ok=True)
    commands=[]; rows=[]
    def run(args):
        start=time.perf_counter()
        try:
            r=subprocess.run([str(x) for x in args],capture_output=True,timeout=120)
            rec=dict(argv=[str(x) for x in args],exit=r.returncode,stdout_hex=r.stdout.hex(),
                     stderr_hex=r.stderr.hex(),seconds=time.perf_counter()-start)
        except subprocess.TimeoutExpired:
            rec=dict(argv=[str(x) for x in args],exit='timeout',seconds=time.perf_counter()-start)
        commands.append(rec)
        (out/'commands.json').write_text(json.dumps(commands,indent=2),encoding='utf8')
        return rec
    def must(args):
        r=run(args)
        if r['exit'] != 0:
            raise RuntimeError('stage failed: '+str(args[0]))
        return r
    identity={}
    for name in ['opt','clang','plugin','objdump']:
        path=pathlib.Path(getattr(a,name)); identity[name]=dict(path=str(path),sha256=sha(path))
        if name!='plugin':
            r=must([path,'--version'])
            identity[name]['version']=bytes.fromhex(r['stdout_hex']).decode(errors='replace')
    if '23.1.7' not in identity['opt']['version'] or '23.1.7' not in identity['clang']['version']:
        raise SystemExit('exact 23.1.7 required')
    (out/'tools.json').write_text(json.dumps(identity,indent=2),encoding='utf8')
    inputs=dict(s.split('=',1) for s in a.input)
    specs={'fla':'flattening(minBlocks=2)','bcf':'bcf(prob=100,loop=1)','sub':'substitution(loop=1)'}
    combos=[()] + [c for n in range(1,4) for c in itertools.combinations(specs,n)]
    for name,source in inputs.items():
        source=pathlib.Path(source).resolve()
        for level in range(4):
            reference=None; reference_obj=None
            for combo in combos:
                label='+'.join(combo) or 'baseline'; d=work/f'{name}-O{level}-{label}'; d.mkdir(exist_ok=True)
                row=dict(input=name,input_sha256=sha(source),level=level,passes=list(combo),seed=1)
                rows.append(row)
                try:
                    must([a.opt,'-passes=verify','-disable-output',source])
                    optimized=d/'optimized.ll'
                    must([a.opt,f'-passes=default<O{level}>','-S',source,'-o',optimized])
                    ir=optimized
                    if combo:
                        ir=d/'obfuscated.ll'
                        # Upstream pipeline order is fixed explicitly, not CLI input order.
                        spec=','.join(specs[k] for k in ['sub','bcf','fla'] if k in combo)
                        args=[a.opt,'-load-pass-plugin='+a.plugin,'-passes=obfuscation,verify',
                              '-obf-all='+spec,'-obf-seed=1','-obf-deterministic','-obf-verify','-S',optimized,'-o']
                        must(args+[ir]); repeat=d/'repeat.ll'; must(args+[repeat])
                        row['repeat_equal']=ir.read_bytes()==repeat.read_bytes()
                        row['ir_changed']=ir.read_bytes()!=optimized.read_bytes()
                        # Diagnostic counterexample: quantify a forbidden post-obfuscation optimizer.
                        post=d/'postopt.ll'
                        must([a.opt,f'-passes=default<O{level}>','-S',ir,'-o',post])
                        row['postopt_counts']=counts(post.read_text())
                    row['optimized_counts']=counts(optimized.read_text())
                    row['obfuscated_counts']=counts(ir.read_text())
                    obj=d/'module.o'
                    must([a.clang,f'-O{level}','-Xclang','-disable-llvm-passes','-c',ir,'-o',obj])
                    asm=must([a.objdump,'-d',obj])
                    assembly=bytes.fromhex(asm['stdout_hex']).decode(errors='replace')
                    (d/'module.asm').write_text(assembly)
                    row['object_sha256']=sha(obj); row['object_bytes']=obj.stat().st_size
                    # Object identity is evidence of difference, not proof of pass survival.
                    if not combo: reference_obj=sha(obj)
                    row['object_differs']=sha(obj)!=reference_obj
                    row['machine_branches']=len(re.findall(r'\b(?:j[a-z]+|b\.[a-z]+|cbnz|cbz)\s',assembly))
                    exe=d/('program.exe' if __import__('os').name=='nt' else 'program')
                    must([a.clang,obj,*a.link_arg,'-o',exe])
                    row['executable_sha256']=sha(exe); row['executable_bytes']=exe.stat().st_size
                    samples=[run([exe]) for _ in range(5)]
                    observable=lambda r: (r['exit'],r.get('stdout_hex'),r.get('stderr_hex'))
                    if not combo: reference=observable(samples[0])
                    row['observable']=observable(samples[0])
                    row['semantic_equal']=all(observable(r)==reference for r in samples)
                    row['run_seconds']=[r['seconds'] for r in samples]
                    row['status']='executed' if row['semantic_equal'] else 'semantic-mismatch'
                except RuntimeError as e:
                    row['status']='failed-closed'; row['reason']=str(e)
                (out/'matrix.json').write_text(json.dumps(rows,indent=2),encoding='utf8')
    # No fall back; no backend/link invocation after this injected load failure.
    missing=work/'missing-output.ll'
    if missing.exists(): missing.unlink()
    failure=run([a.opt,'-load-pass-plugin='+str(work/'absent-plugin'),'-passes=obfuscation,verify',
                 '-S',next(iter(inputs.values())),'-o',missing])
    (out/'fail-closed.json').write_text(json.dumps(dict(exit=failure['exit'],new_ir=missing.exists(),
        backend_invoked=False,published=False,scope='probe harness only'),indent=2),encoding='utf8')

if __name__=='__main__': main()

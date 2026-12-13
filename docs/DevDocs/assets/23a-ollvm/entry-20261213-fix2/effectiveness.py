"""Inspect instruction streams, including a diagnostic forbidden post-IR optimizer."""
import argparse
import hashlib
import json
import pathlib
import re
import subprocess

def main():
    p=argparse.ArgumentParser()
    for key in ['work','receipt','clang','objdump']: p.add_argument('--'+key,required=True)
    a=p.parse_args(); work=pathlib.Path(a.work); receipt=pathlib.Path(a.receipt)
    rows=json.loads((receipt/'matrix.json').read_text()); results=[]; failed=False
    def run(args):
        r=subprocess.run([str(x) for x in args],capture_output=True,timeout=120)
        if r.returncode: raise RuntimeError(r.stderr.decode(errors='replace'))
        return r.stdout
    def instructions(obj):
        text=run([a.objdump,'-d','--no-show-raw-insn',obj]).decode()
        # Ignore source/file headers, retain address, opcode, operand stream.
        return '\n'.join(s.strip() for s in text.splitlines() if re.match(r'^\s*[0-9a-f]+:',s))
    for row in rows:
        if row.get('status')!='executed': failed=True; continue
        label='+'.join(row['passes']) or 'baseline'; level=row['level']
        directory=work/f'effect-O{level}-{label}'
        baseline=work/f'effect-O{level}-baseline'
        base=instructions(baseline/'module.o'); actual=instructions(directory/'module.o')
        rec=dict(level=level,passes=row['passes'],backend_instructions_differ=actual!=base,
                 instruction_sha256=hashlib.sha256(actual.encode()).hexdigest(),
                 baseline_instruction_sha256=hashlib.sha256(base.encode()).hexdigest())
        if row['passes']:
            obj=directory/'postopt.o'
            run([a.clang,f'-O{level}','-Xclang','-disable-llvm-passes','-c',directory/'postopt.ll','-o',obj])
            post=instructions(obj)
            exe=directory/'postopt-program'
            run([a.clang,obj,'-o',exe])
            r=subprocess.run([str(exe)],capture_output=True,timeout=30)
            rec.update(postopt_instructions_differ=post!=base,
                       postopt_instruction_sha256=hashlib.sha256(post.encode()).hexdigest(),
                       postopt_semantic_equal=[r.returncode,r.stdout.hex(),r.stderr.hex()]==row['observable'])
            (receipt/f'O{level}-{label}.asm.txt').write_text(actual+'\n\n; diagnostic postopt\n'+post)
            # Descriptive retention, never a security strength claim.
            failed |= (not rec['backend_instructions_differ'] or not rec['postopt_instructions_differ']
                       or not rec['postopt_semantic_equal'])
        results.append(rec)
    (receipt/'effectiveness.json').write_text(json.dumps(results,indent=2))
    if failed: raise SystemExit('effectiveness/semantics incomplete; inspect rows')

if __name__=='__main__': main()

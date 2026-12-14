"""Diagnostic object comparison from real CLI IR; never CLI success evidence.

Compile the plain CLI IR with LLVM passes disabled to compare with the captured
obfuscated backend object. Only xiao_entry is disassembled, excluding identity data.
"""
import argparse,gzip,hashlib,json,os,pathlib,re,subprocess
P=pathlib.Path
def sha(data):return hashlib.sha256(data).hexdigest()
def main():
 p=argparse.ArgumentParser();p.add_argument('--receipt',required=True);p.add_argument('--sdk',required=True);p.add_argument('--work',required=True);a=p.parse_args()
 receipt=P(a.receipt);work=P(a.work);work.mkdir(parents=True,exist_ok=True);sdk=P(a.sdk);ext='.exe' if os.name=='nt' else '';rows=[]
 for source in ['sub-iterator','arithmetic-iterator']:
  plain=receipt/(source+'-O0-plain')/'plain.ll';changed=receipt/(source+'-O0-sub');record_path=changed/'record.json'
  if not plain.exists() or not record_path.exists():continue
  record=json.loads(record_path.read_text());raw=gzip.open(changed/'optimized.ll.gz','rb').read();triple=re.search(rb'target triple = "([^"]+)"',raw).group(1).decode()
  obj=work/(source+'-plain.o');cmd=[str(sdk/'bin'/('clang'+ext)),'-target',triple,'-O0','-Xclang','-disable-llvm-passes','-c',str(plain),'-o',str(obj)]
  built=subprocess.run(cmd,capture_output=True,timeout=60);case=receipt/(source+'-machine-code');case.mkdir(exist_ok=True);(case/'plain-compile.stdout.log').write_bytes(built.stdout);(case/'plain-compile.stderr.log').write_bytes(built.stderr)
  row=dict(source=source,plain_compile_argv=cmd,plain_compile_exit=built.returncode,scope='diagnostic plain object compiled from actual CLI plain.ll; obfuscated object captured during actual CLI',sub_counts=record.get('counts'),objects=[]);rows.append(row)
  if built.returncode:continue
  captured=changed/'backend.o.gz'
  if not captured.exists():row['status']='not_run';row['reason']='no captured complete backend object';continue
  changed_obj=work/(source+'-sub.o');changed_obj.write_bytes(gzip.open(captured,'rb').read())
  for label,path in [('plain',obj),('sub',changed_obj)]:
   command=[str(sdk/'bin'/('llvm-objdump'+ext)),'--disassemble-symbols=xiao_entry','--no-show-raw-insn',str(path)]
   result=subprocess.run(command,capture_output=True,timeout=60);(case/(label+'.disassembly.log')).write_bytes(result.stdout);(case/(label+'.stderr.log')).write_bytes(result.stderr)
   body=result.stdout.decode(errors='replace').split('<xiao_entry>:',1)[-1];normalized='\n'.join(re.sub(r'^\s*[0-9a-f]+:\s*','',line) for line in body.splitlines() if re.match(r'^\s*[0-9a-f]+:',line))
   row['objects'].append(dict(case=label,argv=command,exit=result.returncode,object_bytes=path.stat().st_size,object_sha256=sha(path.read_bytes()),disassembly_bytes=len(result.stdout),disassembly_sha256=sha(result.stdout),instruction_lines=len(normalized.splitlines()),normalized_instruction_sha256=sha(normalized.encode())))
  row['different_user_entry_instructions']=len(row['objects'])==2 and all(o['exit']==0 for o in row['objects']) and row['objects'][0]['normalized_instruction_sha256']!=row['objects'][1]['normalized_instruction_sha256']
  obj.unlink(missing_ok=True);changed_obj.unlink(missing_ok=True)
 (receipt/'machine-code-comparison.json').write_text(json.dumps(dict(scope='diagnostic only, not a substitute for actual CLI identity and execution',records=rows),indent=2)+'\n');print(json.dumps(rows))
if __name__=='__main__':main()

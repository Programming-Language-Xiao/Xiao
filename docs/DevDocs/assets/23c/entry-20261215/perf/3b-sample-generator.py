"""Generate bounded deterministic depth/width stress sources for 23C-3B."""
import hashlib,json,pathlib
P=pathlib.Path;root=P(__file__).resolve().parent.parent/'perf-128-revalidation'/'sources';root.mkdir(parents=True,exist_ok=True);out=[]
for count in [4,8,12,16,24,32,48,64]:
 lines=['def branch_probe(bool flag) -> int','    result = 0']
 for i in range(count):lines+=['    if flag',f'        result = result + {i+1}']
 lines+=['    return result','','print(branch_probe(false))','print(branch_probe(true))','']
 path=root/f'wide-{count}.xiao';path.write_text('\n'.join(lines),encoding='utf-8');out.append(dict(case=path.stem,shape='sequential wide branch chain',branch_count=count,bytes=path.stat().st_size,sha256=hashlib.sha256(path.read_bytes()).hexdigest()))
for depth in [4,8,12,16,20,24]:
 lines=['def deep_probe(bool flag) -> int'];indent='    '
 for _ in range(depth):lines += [indent+'if flag'];indent+='    '
 lines += [indent+'return 1']
 for level in range(depth-1,-1,-1):lines += ['    '*(level+1)+'else','    '*(level+2)+'return 0']
 lines+=['','print(deep_probe(false))','print(deep_probe(true))','']
 path=root/f'deep-{depth}.xiao';path.write_text('\n'.join(lines),encoding='utf-8');out.append(dict(case=path.stem,shape='nested conditional depth',depth=depth,bytes=path.stat().st_size,sha256=hashlib.sha256(path.read_bytes()).hexdigest()))
(P(__file__).resolve().parent.parent/'perf-128-revalidation'/'generated-sources.json').write_text(json.dumps(out,indent=2)+'\n')
print([(x['case'],x['bytes']) for x in out])

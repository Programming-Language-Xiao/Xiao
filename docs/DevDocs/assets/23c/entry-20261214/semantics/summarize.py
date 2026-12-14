"""Render local semantic evidence; executed matrix and passed matrix are distinct."""
import collections,hashlib,json,pathlib
P=pathlib.Path;root=P(__file__).resolve().parent
all_runs={}
for directory in sorted(root.iterdir()):
 if not directory.is_dir() or not (directory/'summary.json').exists():continue
 j=json.loads((directory/'summary.json').read_text(encoding='utf-8'));rows=j['records'];initial=[r for r in rows if not r['repeat'] and r.get('finished')];repeats=[r for r in rows if r['repeat'] and r.get('finished')]
 for r in rows:
  counts=collections.Counter();limited=[]
  for f in r.get('observed_report',{}).get('functions',[]):
   for e in f.get('passes',[]):
    counts[e['id']]+=e.get('transformations',0)
    if e.get('budget_limited'):limited.append(dict(function=f['name'],pass_id=e['id']))
  r['observed_counts']=dict(counts);r['observed_budget_limited']=limited
 verdict=dict(scope='23C-2A actual CLI evidence; complete means execution only',complete=j['complete'],expected_initial=len(j['selected_sources'])*len(j['levels'])*len(j['masks']),finished_initial=len(initial),finished_repeats=len(repeats),statuses=dict(collections.Counter(r['status'] for r in initial)),rejection_codes=dict(collections.Counter(r.get('code') for r in initial if r['status']=='rejected')),semantic_mismatches=[r['case'] for r in rows if r.get('semantic_equal') is False],sub_successes=[dict(case=r['case'],counts=r.get('counts'),exe_sha256=r.get('exe_sha256')) for r in initial if r['status']=='success' and 'sub' in r['passes']],triple_attempts=[dict(case=r['case'],status=r['status'],code=r.get('code'),counts=r.get('counts'),observed_counts=r['observed_counts'],observed_budget_limited=r['observed_budget_limited'],observed_ir_growth=r.get('observed_ir_growth')) for r in initial if len(r['passes'])==3],release_authorized=False,r4_closed=False)
 (directory/'verdict.json').write_text(json.dumps(verdict,indent=2)+'\n');all_runs[directory.name]=verdict
 lines=['# '+directory.name+' semantic matrix','', '原始 [summary.json](summary.json) 保存 argv、CLI 返回、运行字节、身份计数、缓存命中、拒绝保护与耗时；每 case 有原始日志、record.json、成功时的 identity.json，以及观察到的内部 staging gzip。complete 只表示脚本执行结束，不代表每种 pass 成功或 R4 关闭。','', 'core SHA256: `'+j['core_sha256']+'`','', 'manifest SHA256: `'+j['manifest_sha256']+'`','', 'Runtime SHA256: `'+j['runtime_sha256']+'`','', '执行进度：'+str(len(initial))+'/'+str(verdict['expected_initial'])+'；重复缓存检查 '+str(len(repeats))+'。状态：`'+json.dumps(verdict['statuses'])+'`。','', '| source | O | pass subset | status | code/phase | miss/hit | counts | seconds | observed IR ratio |','|---|---|---|---|---|---|---|---|---|']
 for r in rows:
  lines.append('| '+r['source']+' | '+str(r['level'])+' | '+('-'.join(r['passes']) or 'plain')+(' repeat' if r['repeat'] else '')+' | ['+r['status']+']('+r['case']+'/record.json) | '+str(r.get('code'))+'/'+str(r.get('stage'))+' | '+str(r.get('cache_hit','N/A'))+' | '+str(r.get('counts',''))+' | '+str(round(r.get('seconds',0),3))+' | '+str(round(r['observed_ir_growth'],3) if 'observed_ir_growth' in r else 'not observed')+' |')
 lines+=['', '每个成功混淆项必须与同 O 的 plain stdout/stderr/exit 逐字相同；plain O1–O3 还与 O0 对比。拒绝不计成功。每个成功混淆项 repeat 必须命中且 EXE SHA 一致。','', '内部 IR 捕获是只读轮询，可能与写入/删除竞争，不能把最后观测的 partial 文件当作最终验证 IR；成功身份中的 source_ir/final_ir SHA 和计数更强。50×/64MiB/300s/1GiB 不变；OBS ratio 是 obfuscated.ll/input.ll 的文件字节比，未加 startup，不能等同产品全部最终增长判断。','', 'plain.ll 是 plain CLI 显式 --emit-llvm 的辅助输出；拒绝项的 no_new_ir 指正式输出位置没有新 .ll，和内部观察副本不矛盾。反汇编为 llvm-objdump 原始 gzip、大小/摘要在 machine_code；若退回完整 EXE，包含 Runtime/身份差异，不能把整文件摘要不同独立当作 pass 生效。']
 (directory/'README.md').write_text('\n'.join(lines)+'\n',encoding='utf-8')
(root/'matrix-verdict.json').write_text(json.dumps(all_runs,indent=2)+'\n')
print(json.dumps({k:dict(complete=v['complete'],finished=v['finished_initial'],expected=v['expected_initial'],statuses=v['statuses']) for k,v in all_runs.items()}))

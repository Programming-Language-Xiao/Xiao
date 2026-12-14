"""Retain all five observations including refusals; descriptive statistics only."""
import collections,json,pathlib,statistics
P=pathlib.Path;root=P(__file__).resolve().parent
def stats(v):return dict(n=len(v),min=min(v),median=statistics.median(v),max=max(v),mean=statistics.mean(v),stdev=statistics.stdev(v) if len(v)>1 else 0) if v else None
platforms={}
for platform in ['windows','linux']:
 p=root/platform/'summary.json'
 if not p.exists():continue
 j=json.loads(p.read_text());groups=collections.defaultdict(list)
 for r in j['records']:
  if r['group']=='cold' and r.get('finished'):groups[(r['source'],r['level'],tuple(r['passes']))].append(r)
 cells=[]
 for (name,level,passes),rows in groups.items():
  byrole=collections.defaultdict(list)
  for r in rows:
   rolepeaks=collections.defaultdict(int)
   for proc in r['process_peaks']:
    role='core' if 'xiao' in proc['name'].lower() else 'opt_and_plugin' if proc['name'].lower().startswith('opt') else 'linker' if proc['name'].lower().startswith(('lld','ld.')) else 'clang' if 'clang' in proc['name'].lower() else 'other'
    rolepeaks[role]=max(rolepeaks[role],proc['peak_rss'])
   for role,value in rolepeaks.items():byrole[role].append(value)
  cells.append(dict(source=name,level=level,passes=passes,trials=[r['case'] for r in rows],statuses=dict(collections.Counter(r['status'] for r in rows)),codes=dict(collections.Counter(str(r.get('code')) for r in rows)),wall_seconds=stats([r['wall_seconds'] for r in rows]),sampled_tree_rss=stats([r['sampled_tree_peak_rss'] for r in rows]),rss_by_role={role:stats(v) for role,v in byrole.items()},ir_growth_with_startup=stats([r['ir']['growth_with_startup'] for r in rows if 'ir' in r]),exe_bytes=stats([r['exe_bytes'] for r in rows if 'exe_bytes' in r]),object_bytes=stats([r['object_bytes'] for r in rows if r.get('object_bytes') is not None]),runtime_seconds=stats([r['runtime_seconds'] for r in rows if 'runtime_seconds' in r])))
 searches=[dict(case=r['case'],status=r['status'],code=r.get('code'),level=r['level'],ir=r.get('ir'),per_function=r.get('per_function'),counts=r.get('counts')) for r in j['records'] if r['group']=='search' and r.get('passes') and r.get('finished')]
 aggregate=dict(complete=j['complete'],cold_trials=sum(len(v) for v in groups.values()),expected_cold_trials=80,cells=cells,search=searches,measurement=j['provenance'],release_authorized=False,thresholds_approved=False)
 (root/platform/'aggregate.json').write_text(json.dumps(aggregate,indent=2)+'\n');platforms[platform]=aggregate
 lines=['# '+platform+' 23C-3A 原始测量摘要','', '每格五次独立工作目录/缓存；统计包含拒绝，未过滤失败。RSS 为子进程树同一时刻采样和各 PID 峰值，插件和 opt 同地址空间，不是单独 plugin RSS。不是正式阈值或性能验收。','', '完整执行：'+str(j['complete'])+'；冷构建进度 '+str(aggregate['cold_trials'])+'/80。','', '| source / O / passes | n | status | wall min/median/max s | sampled tree median/max MiB | IR ratio median/max 含 startup |','|---|---|---|---|---|---|']
 for c in cells:
  w=c['wall_seconds'];m=c['sampled_tree_rss'];ir=c['ir_growth_with_startup'];lines.append('| '+c['source']+' / '+str(c['level'])+' / '+('-'.join(c['passes']) or 'plain')+' | '+str(w['n'])+' | '+str(c['statuses'])+' | '+str([round(w[k],3) for k in ['min','median','max']])+' | '+str([round(m[k]/1048576,2) for k in ['median','max']])+' | '+str([round(ir[k],3) for k in ['median','max']] if ir else 'N/A plain')+' |')
 lines+=['', '每条原始 argv、材料身份、状态、保护断言、IR/对象/EXE 大小与 SHA、逐函数报告见 summary.json 和各 case/record.json。RSS 原始时序见 rss-samples.jsonl.gz；实际间隔均值/最大值在记录中。原始 wall 只包含 CLI build，从 spawn 前至退出，不含 gzip/反汇编/产物运行。运行时间单次、不预热，非吞吐基线；未采运行峰值内存。','', '所有工作目录唯一，未命中产品缓存；OS 文件页缓存未清空，不冒称磁盘/OS 冷启动。plain 每格保留 --emit-llvm，其辅助输出 IO 是与 obf 比较的混杂。内部 IR/对象捕获有竞争且增加 IO/CPU，不等于无观察开销的速度；成功 IR reconstructed 摘要应与身份匹配。','', 'plugin RSS 无独立进程，计入 opt。短命 clang/linker 可能漏采，缺失角色不是 0 内存。采样树峰值不是各角色峰值之和，采样值可低于真实瞬时峰值。']
 (root/platform/'README.md').write_text('\n'.join(lines)+'\n',encoding='utf-8')
print(json.dumps({k:dict(complete=v['complete'],cold_trials=v['cold_trials'],cells=len(v['cells'])) for k,v in platforms.items()}))

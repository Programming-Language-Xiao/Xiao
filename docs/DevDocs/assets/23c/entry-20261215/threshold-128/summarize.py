"""Review 128x evidence; historical measurement-script labels are not policy proof."""
import collections,hashlib,json,pathlib
P=pathlib.Path;root=P(__file__).resolve().parent;results={}
for platform in ['windows','linux']:
 d=root/platform;path=d/'measured/summary.json'
 if not path.exists():continue
 j=json.loads(path.read_text());rows=j['records'];results[platform]=dict(measurement_complete=j['complete'],records=[dict(case=r['case'],status=r['status'],code=r.get('code'),stage=r.get('stage'),counts=r.get('counts'),wall_seconds=r.get('wall_seconds'),tree_peak_rss=r.get('sampled_tree_peak_rss'),ir=r.get('ir'),machine_code=r.get('machine_code')) for r in rows])
 for r in rows:
  if r.get('status')=='success' and r['passes']:
   identity=json.loads((d/'measured'/r['case']/'identity.json').read_text());assert identity['budget_policy']=='23c-128x-64MiB-300s-1GiB-v1';assert r['ir']['matches_identity'];assert r['ir']['growth_with_startup']<=128 and r['ir']['reconstructed_final_bytes']<=67108864;assert r['wall_seconds']<=300;assert max(p['peak_rss'] for p in r['process_peaks'])<=1073741824
  if r.get('status')=='rejected':assert all(r[k] for k in ['old_preserved','no_new_ir','no_success_cache'])
 cache=d/'cache/summary.json'
 if cache.exists():results[platform]['cache']=json.loads(cache.read_text())
 quick=d/'quick.json'
 if quick.exists():
  q=json.loads(quick.read_text());results[platform]['quick']=dict(complete=q['complete'],records=len(q['records']))
 results[platform]['checks']={p.name:json.loads(p.read_text())['status'] for p in d.glob('*.command.json')}
 lines=['# '+platform+' 128×实际验证','', '只使用星崽2026-12-15书面批准的候选限额；不授权发布。原始case、CLI/运行日志、IR gzip、RSS时序、机器码和身份在measured/；缓存闭环在cache/；quick与构建/回归日志在本目录。','', '复用3A measure.py的provenance.budgets和thresholds_approved为旧脚本固定历史标签（50×/false），不是本轮执行策略；本轮以批准记录、新核心身份budget_policy、opt显式参数及代码为准。原测量摘要不篡改，避免将历史脚本标签冒充实参。','', '| case | status/code | counts | wall s | final IR bytes/ratio | tree RSS MiB |','|---|---|---|---|---|---|']
 for r in rows:
  ir=r.get('ir',{});lines.append('| '+r['case']+' | '+r['status']+'/'+str(r.get('code'))+' | '+str(r.get('counts'))+' | '+str(round(r.get('wall_seconds',0),3))+' | '+str(ir.get('reconstructed_final_bytes'))+'/'+str(round(ir['growth_with_startup'],3) if ir else None)+' | '+str(round(r.get('sampled_tree_peak_rss',0)/1048576,2))+' |')
 lines+=['', '测量为20ms请求轮询（实际间隔见record）；Windows工作集/Linux /proc RSS，插件与opt同地址空间，树求和共享页重复、短命进程可能漏采，不能证明瞬时硬RSS。单次wall含CLI全部开销，非5次性能验收。成功final IR摘要重建与正式身份匹配，未把gzip大小当IR。','', '检查状态：`'+json.dumps(results[platform]['checks'])+'`。quick为'+str(results[platform].get('quick'))+'。macOS本轮未运行。','', '超128×或64MiB的产品边界由长度级单测验证；本轮没有声称构造了超界真实CLI成功后拒绝语料。control/O1的OBF-008仍原样保留，128×不绕过效果检查。']
 (d/'README.md').write_text('\n'.join(lines)+'\n',encoding='utf-8')
(root/'review.json').write_text(json.dumps(results,indent=2)+'\n');print(json.dumps({k:dict(measured=v['measurement_complete'],quick=v.get('quick'),checks=v['checks']) for k,v in results.items()}))

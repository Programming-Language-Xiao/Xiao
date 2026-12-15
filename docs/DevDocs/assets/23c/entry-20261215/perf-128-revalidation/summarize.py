"""Summarize new 128x receipts, preserving rejection and incomplete samples."""
import collections,json,pathlib,statistics
P=pathlib.Path;r=P(__file__).resolve().parent;output={}
def stats(v):return dict(n=len(v),min=min(v),median=statistics.median(v),max=max(v),stdev=statistics.stdev(v) if len(v)>1 else 0) if v else None
for name in ['windows-cold','windows-stress','linux-cold','linux-stress','linux-over']:
 p=r/name/'summary.json'
 if not p.exists():continue
 j=json.loads(p.read_text());groups=collections.defaultdict(list)
 for row in j['records']:
  if row.get('finished'):groups[(row['source'],tuple(row['passes']))].append(row)
 cells=[]
 for (source,passes),rows in groups.items():
  cells.append(dict(source=source,passes=passes,cases=[x['case'] for x in rows],statuses=dict(collections.Counter(x['status'] for x in rows)),codes=dict(collections.Counter(str(x.get('code')) for x in rows)),wall=stats([x['wall_seconds'] for x in rows]),tree_rss=stats([x['sampled_tree_peak_rss'] for x in rows]),process_rss=stats([max((p['peak_rss'] for p in x['process_peaks']),default=0) for x in rows]),ir_growth=stats([x['ir']['growth_with_startup'] for x in rows if 'ir' in x]),ir_bytes=stats([x['ir']['reconstructed_final_bytes'] for x in rows if 'ir' in x]),exe_bytes=stats([x['exe_bytes'] for x in rows if 'exe_bytes' in x]),object_bytes=stats([x['object_bytes'] for x in rows if x.get('object_bytes') is not None])))
 aggregate=dict(complete=j['complete'],records=len(j['records']),cells=cells,measurement=j['provenance'],release_authorized=False);output[name]=aggregate;(r/name/'aggregate.json').write_text(json.dumps(aggregate,indent=2)+'\n')
 lines=['# '+name,'','[summary.json](summary.json)是原始逐次记录；aggregate.json保留拒绝，统计不删样本。RSS为采样下界，树求和包含共享页重复；插件与opt共享地址空间。产品缓存冷、OS页缓存未清空。','', '| source/passes | n/status | wall min/median/max s | process peak max MiB | IR max bytes/ratio |','|---|---|---|---|---|']
 for c in cells:
  lines.append('| '+c['source']+'/'+('-'.join(c['passes']) or 'plain')+' | '+str(c['wall']['n'])+'/'+str(c['statuses'])+' | '+str([round(c['wall'][k],3) for k in ['min','median','max']])+' | '+str(round(c['process_rss']['max']/1048576,2))+' | '+str(c['ir_bytes']['max'] if c['ir_bytes'] else None)+'/'+str(round(c['ir_growth']['max'],3) if c['ir_growth'] else None)+' |')
 (r/name/'README.md').write_text('\n'.join(lines)+'\n',encoding='utf-8')
(r/'aggregate.json').write_text(json.dumps(output,indent=2)+'\n');print(json.dumps({k:dict(complete=v['complete'],records=v['records'],cells=len(v['cells'])) for k,v in output.items()}))

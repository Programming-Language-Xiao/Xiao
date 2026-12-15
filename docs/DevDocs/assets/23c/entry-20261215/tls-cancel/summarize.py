"""Keep CLI success, expected execution errors, build blockers and internal tests distinct."""
import collections,json,pathlib
P=pathlib.Path;r=P(__file__).resolve().parent;overview={}
for name in ['windows','windows-http','windows-server','linux-http','linux-tls-blocker']:
 p=r/name/'summary.json'
 if not p.exists():continue
 j=json.loads(p.read_text());bs=j['builds'];runs=j['records'];aggregate=dict(scope=j['scope'],complete=j['complete'],build_statuses=dict(collections.Counter(b.get('status','unknown') for b in bs)),builds=len(bs),runs=len(runs),run_statuses=dict(collections.Counter(x.get('status','running') for x in runs)),expected_runtime_errors=dict(collections.Counter(x.get('expected_error_code','not_recorded') for x in runs if x.get('expected_error_code'))),materials=j['materials'],release_authorized=False);overview[name]=aggregate
 lines=['# '+name+' HTTP/TLS/取消回执','', '实际CLI构建与可执行文件运行分开统计。record status=success表示对应语义断言通过，可能是预期HTTP_TIMEOUT/HTTP_PROTOCOL/取消退出，绝不表示错误请求成功。旧失败保留，不以complete升级为全范围关闭。','', 'complete='+str(j['complete'])+'；构建='+str(len(bs))+'，运行='+str(len(runs))+'。','', '| build | status | exit/code | cache_hit | EXE SHA |','|---|---|---|---|---|']
 for b in bs:lines.append('| '+b['case']+' | '+b.get('status','running')+' | '+str(b['exit'])+'/'+str(b['response'].get('error',{}).get('code',b['response'].get('code')))+' | '+str(b.get('cache_hit','N/A'))+' | '+b.get('exe_sha256','not_generated')+' |')
 lines+=['', '| run | scenario | status | runtime exit | stdout / stderr hex | peer EOF / listener closed |','|---|---|---|---|---|---|']
 for x in runs:lines.append('| '+x['case']+' | '+x['scenario']+' | '+x.get('status','running')+' | '+str(x.get('exit'))+' | '+str(x.get('stdout_hex'))+' / '+str(x.get('stderr_hex'))+' | '+str(x.get('peer',{}).get('eof'))+' / '+str(x.get('listener_closed_after_exit'))+' |')
 lines+=['', '原始summary.json含argv、CLI JSON、源码/核心/Runtime/HTTP/manifest证据SHA；*.stdout/stderr.log、*.run.*和identity原字节保留。运行端口和时序随次变化，但被测stdout/stderr逐字比较，不归一化。TLS请求若在plain构建因crypto能力拒绝，仅为build failed/not_run TLS，不是证书失败。','', '网络观测只证明本次peerEOF/监听关闭和线程结束；40轮client复用不是内部全计数归零。内部test报告独立，不能替代混淆CLI。']
 (r/name/'README.md').write_text('\n'.join(lines)+'\n',encoding='utf-8');(r/name/'aggregate.json').write_text(json.dumps(aggregate,indent=2)+'\n')
for platform in ['windows','linux']:
 d=r/(platform+'-internal')
 if d.exists():overview[platform+'-internal']={p.name:json.loads(p.read_text()) for p in d.glob('*.command.json')}
(r/'overview.json').write_text(json.dumps(overview,indent=2)+'\n');print(json.dumps({k:dict(complete=v.get('complete'),builds=v.get('builds'),runs=v.get('runs')) for k,v in overview.items()}))

"""Derive review receipts without modifying original JSON. Run Windows before WSL."""
import hashlib,json,pathlib,shutil
P=pathlib.Path;root=P(__file__).resolve().parent;repo=root.parents[5]
def sha(p):return hashlib.sha256(P(p).read_bytes()).hexdigest()
def read(p):return json.loads(P(p).read_text(encoding='utf-8'))
def write(p,v):P(p).write_text(json.dumps(v,ensure_ascii=False,indent=2)+'\n',encoding='utf-8')
def summarize(platform,selections):
 folder=root/(platform+'-1b'); rows=[]
 base_manifest=repo/'core/rust/crates/xiao-codegen-llvm/src/obfuscation'/('windows.json' if platform=='windows' else 'linux.json')
 for case,status,files in selections:
  evidence=[]
  for name in files:
   path=folder/name;j=read(path)
   evidence.append(dict(path=name,sha256=sha(path),complete=j.get('complete'),core_sha256=j.get('core_sha256'),runtime_sha256=j.get('runtime_sha256'),records=j['records']))
  manifest=folder/(case+'.manifest.json')
  materials=[]
  if manifest.exists():
   bm=read(base_manifest);vm=read(manifest)
   for b,v in zip(bm['files'],vm['files']):
    if b['sha256']!=v['sha256']:materials.append(dict(role=v['role'],base=b,variant=v))
  rows.append(dict(case=case,status=status,base_core_sha256=read(folder/'baseline.json')['core_sha256'],base_manifest_sha256=sha(base_manifest),variant_manifest_sha256=sha(manifest) if manifest.exists() else None,changed_materials=materials,evidence=evidence))
 if platform=='windows':
  rows += [dict(case='runtime (1A inherited)',status='success',evidence='../windows-runtime-variant.json',restored='../windows-runtime-restored.json'),dict(case='http',status='failed',evidence='../windows-http-1b/summary.json',diagnosis='../windows-http-1b/diagnosis.json',linker_replay='../windows-http-1b/link-replay.json'),dict(case='rtti',status='not_run',evidence='../rtti-eh/status.json'),dict(case='eh',status='not_run',evidence='../rtti-eh/status.json'),dict(case='abi',status='not_run',reason='真实 ABI 配置不匹配全类别尚未覆盖；架构/摘要拒绝不能替代')]
 else:
  rows += [dict(case='crt',status='failed',evidence='crt.json',reason='原探针白名单未接受 X11-PROTOCOL-007，断言先于保护性断言中止；不得补造 old EXE/IR/cache 结果'),dict(case='http',status='not_run'),dict(case='rtti/eh/abi',status='not_run')]
 write(folder/'review-matrix.json',dict(scope='23C-1B evidence review',records=rows,release_authorized=False,r4_closed=False))
 lines=['# '+platform+' 1B 测试证据汇总','', '最终复核以本文件及 [review-matrix.json](review-matrix.json) 为准；历史 matrix 保留原样，其中 failed/complete 仅描述当次执行。所有原始 JSON 未覆盖。complete 不等于 R4 关闭。','', '| 子项 | 最终状态 | 证据 |','|---|---|---|']
 for row in rows:
  paths=[e['path'] for e in row['evidence']] if isinstance(row.get('evidence'),list) else [row.get('evidence','')]
  lines.append('| '+row['case']+' | '+row['status']+' | '+', '.join('['+p+']('+p+')' for p in paths if p)+' |')
 lines+=['','success 指真实 CLI 成功及运行语义相等；rejected 指预期坏材料被接纳后真实构建失败且保护断言通过；failed 指仍有真实构建失败或测试中断；not_run 指未完成有效实测。','', '核心重编会改变 core SHA，属于身份混杂因素，不能声称 miss 仅由材料变化导致。恢复使用原核心字节。成功项运行 stdout 为 `0\\n0\\n1\\n1\\n`、stderr 为空、exit=0；失败项没有可运行的新 EXE，其输出记为未生成。成功项旧 EXE/无 IR/无缓存失败保护断言为 N/A，不能从成功推断失败保护。','', '## SHA、运行与缓存逐条复核','']
 for row in rows:
  if not isinstance(row.get('evidence'),list):continue
  lines += ['### '+row['case'],'', 'base core SHA256: `'+row['base_core_sha256']+'`','', 'base manifest SHA256: `'+row['base_manifest_sha256']+'`','', 'variant manifest SHA256: `'+str(row['variant_manifest_sha256'])+'`','']
  for material in row['changed_materials']:
   lines += ['变更材料 '+material['role']+'：`'+material['base']['path']+'` SHA `'+material['base']['sha256']+'` → `'+material['variant']['path']+'` SHA `'+material['variant']['sha256']+'`','']
  mf=folder/(row['case']+'.manifest.json')
  if mf.exists():
   m=read(mf);bm=read(base_manifest)
   for f in m['files']:
    b=next((b for b in bm['files'] if b['role']==f['role'] and P(b['path']).name==P(f['path']).name),None)
    if b and (f['sha256']!=b['sha256']):lines+=['材料 '+f['role']+': base `'+b['sha256']+'` → variant `'+f['sha256']+'`','']
  for e in row['evidence']:
   lines+=['原始 ['+e['path']+']('+e['path']+') SHA256 `'+e['sha256']+'`；core `'+str(e['core_sha256'])+'`；runtime `'+str(e['runtime_sha256'])+'`；complete='+str(e['complete'])+'。','', '| case | exit / code / phase | cache_hit | EXE SHA256 | stdout / stderr hex / runtime exit | old / no IR / no success cache |','|---|---|---|---|---|---|']
   for r in e['records']:
    lines.append('| '+str(r['case'])+' | '+str(r.get('exit'))+' / '+str(r.get('code'))+' / '+str(r.get('stage'))+' | '+str(r.get('cache_hit','N/A'))+' | '+str(r.get('exe_sha256','未记录/未生成'))+' | '+str(r.get('stdout_hex','未生成'))+' / '+str(r.get('stderr_hex','未生成'))+' / '+str(r.get('runtime_exit','N/A'))+' | '+str(r.get('old_preserved','N/A'))+' / '+str(r.get('no_new_ir','N/A'))+' / '+str(r.get('no_new_success_cache','N/A'))+' |')
   lines+=['']
 lines+=['## 日志与边界','', '本目录的 `*-build.*.log`、`*-plan.*.log`、`*-cli.*.log` 与各 JSON 是原始构建/链接选择/CLI 证据。完整文件 SHA 索引见 [evidence-index.json](evidence-index.json)。','']
 if platform=='windows':
  lines+=['补存的实际 CLI stdout/stderr、身份回读见 `captured-cli/`；历史 clang JSON 省略 response/argv，未伪造补齐。clang.json 仅 initial 成功，续跑由 clang-resumed.json 衔接；linker.json 的环境探测失败由 linker-retry.json 取代最终结果，历史失败仍保留。','', 'CRT：crt-confirmed.json 的 X11-PROTOCOL-007/build 为匹配 manifest 后真实链接失败，旧 EXE 保持、无新 IR/成功缓存。原 crt.json/旧 matrix 的 failed 是探针错误码白名单断言，不能替代最终 confirmed 证据。独立 CRT 符号诊断见 crt-symbol-diagnostic.json / crt-symbol-link.stderr.log，不等同真实 ABI 全类别覆盖。','', 'HTTP 归档与当前 release 构建字节相同，plain 成功；混淆失败原因与真实 linker 命令详见 [HTTP 诊断](../windows-http-1b/README.md)。HTTP miss/hit/恢复与内嵌 HTTP 摘要闭环均未完成。','', 'RTTI/EH：[状态与原因](../rtti-eh/README.md)，未完成真实插件构建/加载，标 not_run。']
 else:
  lines+=['交接称 linker-restored 只有两条，但本轮开始时原始 JSON 已为三条且 complete=true，initial/repeat 都 hit，EXE SHA 相同；没有覆盖它。额外 CLI 复核见 linker-restored-verified.json（如存在）。','', 'CRT 仅保留实际失败和探针中止，不把不完整断言升级为 rejected。']
 lines+=['', '仍缺：有效 HTTP；真实 ABI/CRT/RTTI/EH 全部类别（现有 CRT 坏归档不等于完整类别）；精确发布前后 kill/断电；macOS 1B 真机。无 commit/push/发布。']
 (folder/'README.md').write_text('\n'.join(lines)+'\n',encoding='utf-8')
 write(folder/'evidence-index.json',[dict(path=str(p.relative_to(folder)).replace('\\','/'),sha256=sha(p),bytes=p.stat().st_size) for p in sorted(folder.rglob('*')) if p.is_file() and p.name!='evidence-index.json'])
if __name__=='__main__':
 import sys
 platform=sys.argv[1]
 if platform=='windows':
  dest=root/'windows-1b/captured-cli';dest.mkdir(exist_ok=True)
  for p in P('D:/Temp/23c1b-paired/cli').glob('*'):
   if p.is_file() and p.name.startswith(('baseline','clang','linker','crt')) and (p.name.endswith('.log') or p.name.endswith('.identity.json')):shutil.copyfile(p,dest/p.name)
  summarize(platform,[('clang','success',['clang.json','clang-resumed.json','clang-restored.json']),('linker','success',['linker-retry.json','linker-restored.json']),('crt','rejected',['crt-confirmed.json'])])
 else:summarize(platform,[('clang','success',['clang.json','clang-restored.json']),('linker','success',['linker.json','linker-restored.json','linker-restored-verified.json'])])

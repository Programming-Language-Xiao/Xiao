"""Render 1C evidence, retaining 1B failures and distinguishing probe completion from R4."""
import hashlib,json,pathlib
P=pathlib.Path;root=P(__file__).resolve().parent
def read(p):return json.loads(p.read_text(encoding='utf-8'))
for platform in ['windows','linux']:
 d=root/(platform+'-http-1c')
 if not (d/'summary.json').exists():continue
 http=read(d/'summary.json');quick=read(d/'quick.json') if (d/'quick.json').exists() else {};audit=read(d/'audit.json') if (d/'audit.json').exists() else {}
 commands={p.name:read(p) for p in sorted(d.glob('*.command.json'))}
 manifest=read(d/'compiled-manifest.json');inputs=manifest.get('http_link_inputs',[])
 lines=['# '+platform+' HTTP 23C-1C','', '本批修复固定混淆链接的 HTTP 系统输入；不改 Runtime/ABI，不发布、不 commit/push。1B 失败记录保留在相邻 1B 目录。complete 仅为探针完成，不等于 R4 关闭。','', '## 清单与身份','', '新增可选 `http_link_inputs`（默认空）。仅含 http 组件的模块逐项校验绝对路径、require_immutable、共享预算 bind_budget（原生/脚本/TAPI），按清单顺序追加到 native/普通显式输入之后，写入 `runtime_link_inputs.http_inputs`。发布前用同函数复核，内容进入身份/缓存键；非 HTTP 不新增该键或参数。','', '固定 HTTP 系统输入：'+ ('、'.join('`'+p+'`' for p in inputs) if inputs else '空；本次 Linux 实际链接无需额外系统库。'),'','清单 SHA256：`'+hashlib.sha256((d/'compiled-manifest.json').read_bytes()).hexdigest()+'`；完整内容见 [compiled-manifest.json](compiled-manifest.json)。Windows 保留 /NODEFAULTLIB，不恢复按名链接。','', '## 实际 CLI','', '[summary.json](summary.json)：complete='+str(http.get('complete'))+'；原始 CLI 与运行日志为各 case 的 stdout/stderr/run 文件。','', '| case | CLI exit | cache_hit | HTTP archive SHA256 | EXE SHA256 | runtime exit |','|---|---|---|---|---|---|']
 for r in http['records']:
  lines.append('| '+r['case']+' | '+str(r['exit'])+' | '+str(r.get('cache_hit','N/A'))+' | '+r['http_sha256']+' | '+r.get('exe_sha256','未生成')+' | '+str(r.get('runtime_exit','N/A'))+' |')
 first=http['records'][0]
 lines+=['', '核心 SHA256：`'+first['core_sha256']+'`；Runtime SHA256：`'+first['runtime_sha256']+'`。每条 manifest/core/archive/runtime 摘要均见原始 summary。','', '所有运行须与 plain 的 stdout/stderr/exit 逐字一致；stdout 为 `0\\n0\\n1\\n1\\n`，stderr 为 HTTP_TIMEOUT，exit=3。身份回读保存在 `*.identity.json`；断言同时覆盖 http 组件、HTTP 归档 SHA 和所有新增 HTTP 系统输入 SHA。归档变体为实际追加未使用原生成员，不是替换摘要。','', '## 非 HTTP 回归与检查','', '[quick.json](quick.json)：complete='+str(quick.get('complete'))+'，records='+str(len(quick.get('records',[])))+'；使用全新独立工作目录/缓存，未放宽普通 quick 17 项断言。','', '[audit.json](audit.json)：'+json.dumps(audit,ensure_ascii=False)+'。非 HTTP 工具身份和 runtime_link_inputs 与 1B 完全相等；核心重编使 core SHA/整体缓存键变化，不声称跨核心 EXE/缓存键不变。完整普通产物身份见 quick-identities.json。','', '| command | status | exit |','|---|---|---|']
 for name,c in commands.items():lines.append('| ['+name+']('+name+') | '+c['status']+' | '+str(c.get('exit'))+' |')
 lines+=['', '原始检查日志按 command label 保存，首次失败及后续复核均保留；构建 jobs=2，Windows/WSL 串行。']
 if platform=='windows':
  lines+=['', 'TS 最终不是全绿：真实 Git 路径全套为 311 pass / 5 skip / 1 fail，唯一残余为既有 git 冷启动 timeout；MSYS 路径独立复核也返回 git timeout。TS 首次 13 项失败，临时进程级 PSExecutionPolicyPreference=Bypass 解决了 PowerShell 12 项；首个精简 PATH 全套为 311 pass / 6 skip / 0 fail，其中 Git 路径错误导致冷启动额外 skip，不能冒称冷启动已通过。详见 environment-followup.json、ts-tests-real-git 与 ts-git-msys-path 日志。未改测试断言/系统持久策略。文档首次失败为两份历史页面缺入链，补 R4 索引后通过。']
 else:
  lines+=['', '探针先遇到 Linux 关闭端口返回 HTTP_CONNECT_FAILED、随后遇到 base 输出与材料目录同名。两次原始结果保存在 initial-closed-port/、initial-output-collision/；详见 probe-followup.json。修正为可选本地 TCP 无响应超时夹具和统一 .exe 输出名，仍严格要求 HTTP_TIMEOUT 及逐字输出比较，未放宽任何断言。最终使用全新工作区。']
 lines+=['', '## macOS 与未覆盖','', 'prepare-macos-product.py 在 SDK libresolv.tbd 存在时登记为 HTTP 专用输入，否则留空；沿用现有 TAPI 内容/系统 dylib 信任边界，不恢复按名查找。本轮未 dispatch，macOS HTTP 与 quick 真机待 CI。','', '仍缺真实 ABI/CRT/RTTI/EH 全类别、精确发布前后 kill/断电、macOS 1B 真机；本地 HTTP 闭环不关闭 R4。RTTI/EH 本轮未重编/加载。HTTP 身份仍受既有受信本地/尽力路径保护假设约束，未升级为不可变执行证明。','', '临时材料清理如有执行，见 cleanup.json；保留原始 JSON/日志/身份及材料 SHA。']
 (d/'README.md').write_text('\n'.join(lines)+'\n',encoding='utf-8')
 index=[dict(path=str(p.relative_to(d)).replace('\\','/'),bytes=p.stat().st_size,sha256=hashlib.sha256(p.read_bytes()).hexdigest()) for p in sorted(d.rglob('*')) if p.is_file() and p.name!='evidence-index.json']
 (d/'evidence-index.json').write_text(json.dumps(index,indent=2)+'\n')

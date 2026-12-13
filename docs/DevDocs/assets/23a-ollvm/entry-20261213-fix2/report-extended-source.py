"""Publish extended correspondence separately from original-source approval."""
import gzip,hashlib,json,pathlib
root=pathlib.Path(__file__).resolve().parent;out=root/'source/audit-llvm23/extended'
rows=json.loads((out/'files.json').read_text(encoding='utf8'));s=json.loads((out/'summary.json').read_text())
assert len(rows)==282 and not any(r['provenance_signed_off'] or r['self_authorship_proven'] for r in rows)
for r in rows:
    c=r['author_fork_comparison']
    if c and 'patch' in c:
        p=root/c['patch'];assert hashlib.sha256(p.read_bytes()).hexdigest()==c['patch_sha256'];gzip.decompress(p.read_bytes())
    assert r['xollvm_full_history_search']['non_shallow']
tags=json.loads((out/'historical-tags.json').read_text())
for source in s['historical_sources']:
    source['tag_commit']=tags[source['version']]['tag_object']['object']['sha']
    source['trust_limit']='official release URL + local full archive SHA256; GPG/attestation not validated'
for r in rows:
    for hit in r['historical_llvm_hits']:hit['commit']=tags[hit['tag'].replace('llvmorg-','')]['tag_object']['object']['sha']
original=root/'source/audit-llvm23/files.json'
old=json.loads(original.read_text(encoding='utf8'))
for prior,new in zip(old,rows):
    assert prior['path']==new['path']
    prior['extended_search']=dict(status=new['extended_status'],content_correspondence_closed=bool(new['content_correspondence_closed']),
        historical_llvm_hits=new['historical_llvm_hits'],author_fork_exact_hits=new['author_fork_exact_hits'],
        comparison=new['author_fork_comparison'],history=new['xollvm_full_history_search'],
        sources_attempted=new['extended_sources_attempted'],gap=new['extended_gap'],proven_self_owned=False)
original.write_text(json.dumps(old,ensure_ascii=False,indent=2),encoding='utf8')
(out/'files.json').write_text(json.dumps(rows,ensure_ascii=False,indent=2),encoding='utf8')
(out/'summary.json').write_text(json.dumps(s,indent=2))
text=f'''# 扩展来源检索：历史LLVM、完整Git与同作者fork

282文件：具体外部内容对应闭合 **{s['content_correspondence_closed']}**，仍缺对应 **{s['correspondence_pending']}**；原始作者/授权独立闭合0，自有权属已证明0，发布签收保持 **0/282**。不要将同作者fork内容命中解释为原始作者授权已经闭合。23B继续关闭。

本轮完整扫描LLVM14.0.6与17.0.6官方源包（路径/本地SHA256/扫描数/tag commit见summary.json、historical-tags.json），加上既有23.1.7全包扫描。用每文件SHA256全包检索；xollvm完整非shallow历史扫描{s['history_commits_scanned']}个可达commit的全部树，按Git blob精确查询所有当前文件，完整命中commit/path索引history-blob-hits.json.gz。当前文件在自身历史命中不算外部来源证明。归档本地摘要未验证历史源包GPG/attestation，不能冒充签名认证。

公开仓库目录列出und3ath的23个仓库，找到相关fork und3ath/ollvm（父仓库llvm/llvm-project），固定ollvm-22.x head **{s['fork_commit']}**。LLVM递归子树API仍truncated，故只接受正命中，不据缺失推断不存在。按Git blob找到{s['fork_exact_discriminating']}个非微小文件精确对应；空文件等不足32字节不作闭合证据。另通过固定commit contents API取得{s['fork_comparisons']}份映射文件原文，给原始SHA256、当前SHA256、许可头、逐文件差异及新增/删除行数。fork-patches为实质对照，不声称复制方向或因果已证明。

fork的Obfuscator路径commits API归档19条记录，记录同作者公开补丁提交；未声称完整fork全历史已穷举。首次raw下载持续超时，改contents API后收集，抓取失败逐文件写fetch_failed。没有检索全部23仓库的全部源码或全互联网相似片段，不能把未命中说成自有。新方法/来源边界逐文件在files.json，失败原因和未决补证要求也逐条保留。

关键发现：Substitution.cpp、Utils.cpp以及部分ADec/公共头与同作者fork存在精确对应；FLA/BCF等若映射原文不同则有固定fork原文到xollvm当前的独立补丁和许可头记录。对应清单files.tsv可直接逐项审阅。没有任何文件仅因作者账号相同、初次提交或根LICENSE存在而标“自有”；缺原作者/导入版本/贡献授权/NOTICE保留证明时保持unproven。

建议可签收固定commit/tag/摘要及内容对应过程；未决原始授权/通知闭包不可签为产品分发许可。即使内容对应已闭合，同作者fork可能只是更早共同来源的另一副本，须维护者逐文件证明。保持GPL/未知许可拒绝与发布责任人独立签收。本轮无产品修改、无commit/push；源码包/大树及下载缓存位于D:/Temp。
'''
(out/'REPORT.md').write_text(text,encoding='utf8')
lines=['path\tstatus\tcontent_correspondence_closed\tfork_exact_paths\tfork_original_sha256\tpatch\tgap']
for r in rows:
    c=r['author_fork_comparison'] or {}
    lines.append('\t'.join([r['path'],r['extended_status'],str(bool(r['content_correspondence_closed'])),
        ';'.join(h['path'] for h in r['author_fork_exact_hits']),c.get('original_sha256',''),c.get('patch',''),r['extended_gap']]))
(out/'files.tsv').write_text('\n'.join(lines)+'\n',encoding='utf8')
print(json.dumps(s,indent=2))

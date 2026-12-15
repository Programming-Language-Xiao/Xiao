"""23D-0 document/source/evidence consistency, not a new compiler execution gate."""
import hashlib,json,pathlib,re,subprocess,urllib.parse
P=pathlib.Path;repo=P(__file__).resolve().parents[5];rec=P(__file__).parent
example=repo/'docs/UseDocs/tooling/cli/obfuscation-example.xiao';source=repo/'docs/DevDocs/assets/23c/entry-20261214/semantics/sources/sub-iterator.xiao';assert example.read_bytes()==source.read_bytes()==b'for value in [1]\n    print(value)\n'
evidence=[];root=repo/'docs/DevDocs/assets/23c/entry-20261215'
for platform in ['windows','linux']:
 path=root/'threshold-128'/platform/'measured/summary.json';j=json.loads(path.read_text());row=next(r for r in j['records'] if r['source']=='sub-iterator' and r['level']==0 and len(r['passes'])==3);assert row['status']=='success' and row['counts']=={'sub':1,'bcf':31,'fla':1};assert (row['runtime_exit'],row['stdout_hex'],row['stderr_hex'])==(0,'310a','');assert row['ir']['matches_identity'] and row['ir']['growth_with_startup']<=128;evidence.append(dict(platform=platform,path=str(path.relative_to(repo)),sha256=hashlib.sha256(path.read_bytes()).hexdigest(),case=row['case'],counts=row['counts']))
path=root/'macos-128-49457157655/macos-semantics.json';j=json.loads(path.read_text());assert j['complete'];rows=[r for r in j['records'] if r['source']=='sub-iterator' and len(r['passes'])==3];assert len(rows)==2
for row in rows:assert row['status']=='success' and row['counts']=={'sub':1,'bcf':31,'fla':1} and (row['runtime_exit'],row['stdout_hex'],row['stderr_hex'])==(0,'310a','')
assert rows[0]['cache_hit'] is False and rows[1]['cache_hit'] is True and rows[0]['exe_sha256']==rows[1]['exe_sha256'];assert (root/'macos-128-49457157655/macos-semantics/sub-iterator.xiao').read_bytes()==example.read_bytes();evidence.append(dict(platform='macos-arm64',run='49457157655',head='59a7699e',path=str(path.relative_to(repo)),sha256=hashlib.sha256(path.read_bytes()).hexdigest(),cases=[r['case'] for r in rows]))
pages=[repo/'docs/UseDocs/tooling/cli/build.md',repo/'docs/UseDocs/tooling/cli/obfuscation-example.md',repo/'docs/UseDocs/tooling/cli/README.md',repo/'docs/UseDocs/README.md'];links=[]
for page in pages:
 text=page.read_text(encoding='utf-8')
 for target in re.findall(r'\[[^\]]*\]\(([^)\s]+)\)',text):
  if urllib.parse.urlsplit(target).scheme:continue
  path=target.split('#')[0]
  if path:assert (page.parent/urllib.parse.unquote(path)).resolve().exists(),(page,target)
  links.append(dict(page=str(page.relative_to(repo)),target=target))
assert 'status: draft' in pages[1].read_text(encoding='utf-8');assert 'status: verified' in pages[0].read_text(encoding='utf-8') # existing ordinary-build status not promoted
rootreadme=repo/'README.md';original=subprocess.check_output(['git','show','HEAD:README.md']);assert rootreadme.read_bytes().replace(b'\r\n',b'\n')==original.replace(b'\r\n',b'\n');text=rootreadme.read_text(encoding='utf-8');assert all(s in text for s in ['236','282','xollvm','https://github.com/Programming-Language-Xiao/Xiao/issues'])
review=repo/'docs/DevDocs/assets/23b/entry-20261213/review/review.json';j=json.loads(review.read_text(encoding='utf-8'));assert j['verdict']=='restricted_23c_continuation_23d_documentation_only' and not j['release_authorized'];assert j['finding_statuses']['C1']=='closed'
result=dict(scope='documentation evidence consistency only; no new compiler run',example_sha256=hashlib.sha256(example.read_bytes()).hexdigest(),source_bytes_match=True,platform_evidence=evidence,local_links_exist=links,anchors_checked_by='bun run check:docs',root_disclosure_unchanged=True,new_page_status='draft',build_page_existing_verified_scope='ordinary build only; obfuscation explicitly unverified',review_sha256=hashlib.sha256(review.read_bytes()).hexdigest(),registry_changed=False,release_authorized=False)
(rec/'doc-evidence.json').write_text(json.dumps(result,indent=2)+'\n');print('Example bytes, three-platform actual CLI records, local links and unchanged root disclosure verified')

"""Check fresh-cache CLI evidence and non-HTTP link identity against the 1B core."""
import hashlib,importlib.util,json,pathlib,sys
P=pathlib.Path;root=P(__file__).resolve().parent;platform=sys.argv[1];quickwork=P(sys.argv[2]);receipt=root/(platform+'-http-1c')
def read(p):return json.loads(P(p).read_text(encoding='utf-8'))
spec=importlib.util.spec_from_file_location('helper',root.parents[2]/'23b/entry-20261213/probe-cli.py')
helper=importlib.util.module_from_spec(spec);spec.loader.exec_module(helper)
http=read(receipt/'summary.json');quick=read(receipt/'quick.json')
assert http['complete'] and len(http['records'])==6
assert [r.get('cache_hit') for r in http['records']]==[None,False,True,False,True,True]
golden=http['records'][0]
for r in http['records']:
 assert r['status']=='success' and r['exit']==0
 assert all(r[k]==golden[k] for k in ['stdout_hex','stderr_hex','runtime_exit'])
assert http['records'][1]['exe_sha256']==http['records'][5]['exe_sha256']
assert http['records'][3]['exe_sha256']==http['records'][4]['exe_sha256']
assert http['records'][1]['http_sha256']!=http['records'][3]['http_sha256']
assert quick['complete'] and len(quick['records'])==17
for r in quick['records']:
 if r['case'] in ['control-O0-fla','denied-O0-fla','error-O0-fla']:assert r['cache_hit']==False
identities={}
for p in quickwork.glob('*.exe'):
 if b'XIAO-OBF-V1\0' not in p.read_bytes():continue
 identity=helper.embedded(p)
 assert 'http' not in identity['runtime_link_inputs']['components']
 assert 'http_inputs' not in identity['runtime_link_inputs']
 identities[p.name]=identity
assert 'control-O0-fla.exe' in identities
old=read(root/(platform+'-1b')/'captured-cli/baseline-initial.identity.json')
assert identities['control-O0-fla.exe']['runtime_link_inputs']==old['runtime_link_inputs']
assert identities['control-O0-fla.exe']['tools']==old['tools']
(receipt/'quick-identities.json').write_text(json.dumps(identities,indent=2)+'\n',encoding='utf-8')
result=dict(http_complete=True,http_cases=6,quick_complete=True,quick_cases=17,non_http_link_identity_equal_1b=True,non_http_tool_identity_equal_1b=True,non_http_http_inputs_absent=True,core_sha_changed_expected=True,extra_http_inputs=len(read(receipt/'base.identity.json')['runtime_link_inputs']['http_inputs']),r4_closed=False,release_authorized=False)
(receipt/'audit.json').write_text(json.dumps(result,indent=2)+'\n');print(json.dumps(result))

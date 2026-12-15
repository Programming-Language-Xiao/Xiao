import hashlib,json,pathlib,re,subprocess
ROOT=pathlib.Path(__file__).resolve().parents[6]; REVIEW=pathlib.Path(__file__).resolve().parents[1]; BASE=REVIEW.parent
assert (ROOT/'core/rust/Cargo.toml').is_file()
sha=lambda p:hashlib.sha256(p.read_bytes()).hexdigest()
head=subprocess.check_output(['git','rev-parse','HEAD'],cwd=ROOT,text=True).strip()
assert head=='2bdfeedf59fb6e18d2c5615be359e09d46072fcc'
inventory=[]
for folder in [BASE/'entry-20261215',BASE/'entry-20261216']:
 for p in sorted(folder.rglob('*')):
  if p.is_file() and p.suffix in ['.json','.log','.md','.rs','.sh','.txt']:
   inventory.append({'path':p.relative_to(ROOT).as_posix(),'bytes':p.stat().st_size,'sha256':sha(p)})
summary_re=re.compile(r'test result: ok\. (\d+) passed; (\d+) failed; (\d+) ignored;')
stats={}
for name in ['25-2-crate-tests.log','25-2-windows-native-final.log','25-2-wsl-regression-final.log']:
 p=BASE/'entry-20261216'/name; matches=[tuple(map(int,m)) for m in summary_re.findall(p.read_text(encoding='utf-8',errors='replace'))]
 stats[name]={'blocks':len(matches),'passed':sum(x[0] for x in matches),'failed':sum(x[1] for x in matches),'ignored':sum(x[2] for x in matches)}
assert stats['25-2-crate-tests.log']=={'blocks':160,'passed':1311,'failed':0,'ignored':92}
checks=json.loads((BASE/'entry-20261216/25-2-baseline-fix-checks.json').read_text(encoding='utf-8-sig'))
baseline=BASE/'entry-20261215/b1-baseline'
for name,digest in checks['sha256'].items():assert sha(baseline/name).lower()==digest.lower()
ci={}
for name in ['workspace','maintenance']:
 d=json.loads((REVIEW/'logs'/f'{name}.json').read_text(encoding='utf-8-sig')); assert d['headSha']==head and d['conclusion']=='success' and all(j['conclusion']=='success' for j in d['jobs']);ci[name]=d
local={}
for name in ['frontend','driver','atomic']:
 matches=[tuple(map(int,m)) for m in summary_re.findall((REVIEW/'logs'/f'{name}.log').read_text(encoding='utf-8-sig',errors='replace'))];local[name]={'passed':sum(x[0] for x in matches),'ignored':sum(x[2] for x in matches),'failed':sum(x[1] for x in matches)}
result={'head':head,'branch':'codex/25-label-fhook','preexisting_untracked':'.codex-tmp/','local_tests':local,'archived_test_totals':stats,'baseline_manifest_hashes_match':True,'ci':ci,'native_test_rerun_this_review':False,'macos_label_specific_native_execution_verified':False,'baseline_scope':'two programs; POSIX paths fixed; native historical baseline IR rebuilt under current identical toolchain conditions, not equality with historical random-path executable','evidence_inventory_files':len(inventory)}
(REVIEW/'logs/inventory.json').write_text(json.dumps(inventory,indent=2)+'\n',encoding='utf-8')
(REVIEW/'logs/verification.json').write_text(json.dumps(result,ensure_ascii=False,indent=2)+'\n',encoding='utf-8');print(json.dumps(result,ensure_ascii=False))

"""Persist immutable run identity and hash every uploaded evidence file, even on failure."""
import argparse,hashlib,json,os,pathlib,subprocess
p=argparse.ArgumentParser();p.add_argument("--initialize");p.add_argument("--finalize");p.add_argument("--require-http",action="store_true");p.add_argument("--require-semantics",action="store_true");p.add_argument("--require-perf",action="store_true");a=p.parse_args()
root=pathlib.Path(a.initialize or a.finalize);root.mkdir(parents=True,exist_ok=True)
if a.initialize:
    keys=["GITHUB_RUN_ID","GITHUB_RUN_ATTEMPT","GITHUB_JOB","GITHUB_SHA","GITHUB_REF","GITHUB_REPOSITORY","RUNNER_OS","RUNNER_ARCH","ImageOS","ImageVersion"]
    data={k:os.environ.get(k) for k in keys};data["checkout_head"]=subprocess.check_output(["git","rev-parse","HEAD"],text=True).strip()
    data["run_url"]="https://github.com/"+os.environ["GITHUB_REPOSITORY"]+"/actions/runs/"+os.environ["GITHUB_RUN_ID"]
    (root/"run.json").write_text(json.dumps(data,indent=2)+"\n")
else:
    product=root/"product.json";product_passed=product.exists() and json.loads(product.read_text()).get("complete") is True
    faults=root/"real-opt-faults.json";faults_passed=faults.exists() and json.loads(faults.read_text()).get("complete") is True
    http=root/"http.json";http_passed=http.exists() and json.loads(http.read_text()).get("complete") is True
    semantics=root/"macos-semantics.json";semantics_passed=semantics.exists() and json.loads(semantics.read_text()).get("complete") is True
    perf=root/"perf-128.json";perf_passed=perf.exists() and json.loads(perf.read_text()).get("complete") is True
    passed=product_passed and faults_passed and (http_passed or not a.require_http) and (semantics_passed or not a.require_semantics) and (perf_passed or not a.require_perf)
    (root/"verdict.json").write_text(json.dumps(dict(product_complete=product_passed,real_opt_faults_complete=faults_passed,http_complete=http_passed,http_required=a.require_http,semantics_complete=semantics_passed,semantics_required=a.require_semantics,perf_complete=perf_passed,perf_required=a.require_perf,all_required_probes_complete=passed,release_ready=False,independent_review="pending"),indent=2)+"\n")
    files=[dict(path=str(f.relative_to(root)),bytes=f.stat().st_size,sha256=hashlib.sha256(f.read_bytes()).hexdigest()) for f in sorted(root.rglob("*")) if f.is_file() and f.name!="artifact-manifest.json"]
    (root/"artifact-manifest.json").write_text(json.dumps(files,indent=2)+"\n")
    if not passed:raise SystemExit("product probe incomplete/failed; evidence preserved")

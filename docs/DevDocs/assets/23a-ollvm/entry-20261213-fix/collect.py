"""23A-FIX identity and per-file license inventory; no product writes."""
import hashlib
import json
import pathlib
import subprocess

OUT = pathlib.Path(__file__).resolve().parent
SRC = pathlib.Path('D:/Temp/xiao-23a/xollvm')

def run(args):
    p = subprocess.run(args, capture_output=True, text=True, errors='replace')
    return dict(argv=args, exit=p.returncode, stdout=p.stdout, stderr=p.stderr)

def digest(path):
    return hashlib.file_digest(path.open('rb'), 'sha256').hexdigest()

if __name__ == '__main__':
    names = run(['git', '-C', str(SRC), 'ls-files'])['stdout'].splitlines()
    rows = []
    for name in names:
        p = SRC / name
        if not p.is_file():
            continue
        text = p.read_text(errors='replace')
        notices = [s.strip() for s in text.splitlines() if any(x in s.lower() for x in
                   ['copyright', 'spdx-license', 'license', 'obfuscator-llvm', 'ollvm', 'github.com/'])]
        rows.append(dict(path=name, sha256=digest(p), notices=notices[:30],
                         review='manual provenance required; root license is not proof of authorship'))
    (OUT/'source-files.json').write_text(json.dumps(rows, ensure_ascii=False, indent=2), encoding='utf8')
    meta = {key: run(['git', '-C', str(SRC), *args]) for key, args in {
        'commit':['rev-parse','HEAD'], 'tree':['rev-parse','HEAD^{tree}'],
        'dirty':['status','--short'], 'remotes':['remote','-v']}.items()}
    meta['inventory_sha256'] = digest(OUT/'source-files.json')
    meta['files'] = len(rows)
    (OUT/'source-identity.json').write_text(json.dumps(meta, indent=2), encoding='utf8')

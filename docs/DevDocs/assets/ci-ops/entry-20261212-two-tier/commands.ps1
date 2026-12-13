# Run from repository root. Read-only remote evidence; no commit/push/dispatch.
$receipt = 'docs/DevDocs/assets/ci-ops/entry-20261212-two-tier'
gh api repos/Programming-Language-Xiao/Xiao/actions/runs/48938081181/attempts/2/jobs > "$receipt/logs/baseline-jobs.json"
gh api repos/Programming-Language-Xiao/Xiao/actions/jobs/150547421623/logs --allow-escape-sequences > "$receipt/logs/baseline-windows.log"
gh api repos/Programming-Language-Xiao/Xiao/actions/jobs/150547421300/logs --allow-escape-sequences > "$receipt/logs/baseline-macos.log"
gh api repos/Programming-Language-Xiao/Xiao/actions/jobs/150547459643/logs --allow-escape-sequences > "$receipt/logs/baseline-linux.log"
gh api repos/Programming-Language-Xiao/Xiao/actions/runs/48974239895/jobs > "$receipt/logs/full-48974239895-jobs.json"
gh api repos/Programming-Language-Xiao/Xiao/check-runs/150631847271/annotations > "$receipt/logs/full-48974239895-default-annotations.json"
gh api repos/Programming-Language-Xiao/Xiao/actions/runs/48974207142/jobs > "$receipt/logs/workspace-48974207142-jobs.json"
# Installed PyYAML 6.x locally via python -m pip install PyYAML.
# Downloaded actionlint v1.7.12 Windows zip and checksums via gh release download.
& "$env:TEMP/ci-ops-actionlint/bin/actionlint.exe" -shellcheck= -pyflakes= .github/workflows/maintenance-regression.yml .github/workflows/workspace-gates.yml > "$receipt/logs/actionlint.log" 2>&1
if ($LASTEXITCODE -ne 0) { throw 'actionlint failed' }
python "$receipt/verify.py" > "$receipt/logs/yaml-conservation.log" 2>&1
if ($LASTEXITCODE -ne 0) { throw 'YAML/conservation failed' }
git diff --check

gh api repos/Programming-Language-Xiao/Xiao/actions/runs/49060070716/jobs > "$receipt/logs/workspace-49060070716-jobs.json"
gh api repos/Programming-Language-Xiao/Xiao/check-runs/150909311770/annotations > "$receipt/logs/workspace-49060070716-annotations.json"

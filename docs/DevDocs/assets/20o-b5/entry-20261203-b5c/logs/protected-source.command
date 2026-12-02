
cmd /c git rev-parse HEAD
if ($LASTEXITCODE -ne 0) { return }
cmd /c git diff --stat --cached
if ($LASTEXITCODE -ne 0) { return }
cmd /c git diff --exit-code -- docs/DevDocs/20o-b5-0-freeze.md docs/DevDocs/assets/20o-b5/entry-20261202-b5-0 core/rust/Cargo.lock tests/benchmarks/Cargo.lock core/rust/crates/xiao-runtime/src/numeric_values/statistics.rs

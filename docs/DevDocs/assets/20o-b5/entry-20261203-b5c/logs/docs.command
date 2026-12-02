$b5DocsExit = "$b5Logs/docs.exit"
if (-not (Test-Path -LiteralPath $b5DocsExit)) { New-Item -ItemType File -Path $b5DocsExit | Out-Null }
bun run check:docs

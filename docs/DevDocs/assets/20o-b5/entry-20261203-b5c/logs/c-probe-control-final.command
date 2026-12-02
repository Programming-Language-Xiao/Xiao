$env:XIAO_INTERNAL_RUN_ENVIRONMENT_NONCE = '0123456789abcdef0123456789abcdef'
$env:XIAO_INTERNAL_RUN_CANCEL_FILE = 'D:/project/Xiao/Xiao/target/b5c/c-probe/checkpoint-cancel'
if (Test-Path -LiteralPath $env:XIAO_INTERNAL_RUN_CANCEL_FILE) { Remove-Item -LiteralPath $env:XIAO_INTERNAL_RUN_CANCEL_FILE }
& target/b5c/c-probe/probe.exe --__xiao-run-control=0123456789abcdef0123456789abcdef

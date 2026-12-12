import pathlib,subprocess,os,json,time
out=pathlib.Path('docs/DevDocs/assets/20o-b8/entry-20261209-b8-4c/fix/logs')
script=r'''import {spawnSync} from 'node:child_process'; import {writeFileSync,rmSync} from 'node:fs'; import {join} from 'node:path'; import {tmpdir} from 'node:os';
const file=join(tmpdir(),'xiao-b8-fix-shell-probe.ps1');writeFileSync(file,'Write-Output 42');
for(const [cmd,args] of [[process.execPath,['-e','console.log(42)']],['powershell.exe',['-NoProfile','-NonInteractive','-Command','Write-Output 42']],['powershell.exe',['-NoProfile','-NonInteractive','-File',file]]]) {let t=performance.now();const r=spawnSync(cmd,args,{encoding:'utf8',timeout:15000});console.log(JSON.stringify({cmd,args,ms:performance.now()-t,status:r.status,stdout:r.stdout,stderr:r.stderr,error:r.error}));}rmSync(file);'''
with (out/'minimal-processes.log').open('wb') as f: subprocess.run(['bun','-e',script],stdout=f,stderr=subprocess.STDOUT)
with (out/'cli-root.log').open('wb') as f:r=subprocess.run(['bun','test','cli/ts'],stdout=f,stderr=subprocess.STDOUT)
(out/'cli-root.exit').write_text(str(r.returncode))

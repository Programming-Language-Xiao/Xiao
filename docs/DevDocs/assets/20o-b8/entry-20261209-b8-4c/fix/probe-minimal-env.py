import os,subprocess,pathlib
out=pathlib.Path('docs/DevDocs/assets/20o-b8/entry-20261209-b8-4c/fix/logs')
env=dict(os.environ)
for k in list(env):
 if k.upper() in ['PATH','PSMODULEPATH']:del env[k]
env['PATH']=r'C:\Users\xiaoc\.bun\bin;C:\Windows\system32;C:\Windows;C:\Windows\System32\WindowsPowerShell\v1.0;D:\Program Dev\Git\cmd'
with (out/'minimal-parent-clean.log').open('wb') as f:
 subprocess.run(['bun','-e',"const t=performance.now();const p=Bun.spawn([process.execPath,'-e','console.log(42)'],{stdout:'pipe'});console.log(performance.now()-t);console.log(await new Response(p.stdout).text());console.log(await p.exited);"],env=env,stdout=f,stderr=subprocess.STDOUT)
 subprocess.run(['powershell.exe','-NoProfile','-NonInteractive','-Command','Get-ExecutionPolicy -List'],env=env,stdout=f,stderr=subprocess.STDOUT)
with (out/'cli-git-minimal-env.log').open('wb') as f:r=subprocess.run(['bun','test','cli/ts/src/ui/git.test.ts'],env=env,stdout=f,stderr=subprocess.STDOUT)
(out/'cli-git-minimal-env.exit').write_text(str(r.returncode))

import pathlib, subprocess, json, hashlib, urllib.request
out=pathlib.Path('docs/DevDocs/assets/23a-ollvm/entry-20261213'); src=pathlib.Path('D:/Temp/xiao-23a/xollvm')
def run(cmd):
 p=subprocess.run(cmd,capture_output=True,text=True,errors='replace'); return {'argv':cmd,'exit':p.returncode,'stdout':p.stdout,'stderr':p.stderr}
(out/'licenses').mkdir(exist_ok=True)
(out/'licenses/xollvm-LICENSE').write_bytes((src/'LICENSE').read_bytes())
files=['CMakeLists.txt','README.md','registration/PluginEntry.cpp','ObfuscationOptions.cpp','.github/workflows/build.yml','.github/workflows/release.yml']
(out/'upstream').mkdir(exist_ok=True)
for name in files:
 (out/'upstream'/name.replace('/','__')).write_bytes((src/name).read_bytes())
meta={'head':run(['git','rev-parse','HEAD']),'upstream':run(['git','-C',str(src),'log','-1','--format=%H %cI %s']),'source_tree':run(['git','-C',str(src),'rev-parse','HEAD^{tree}']),'dirty':run(['git','-C',str(src),'status','--short']),'sha256':{}}
llvm=pathlib.Path('D:/LLVM23-full/clang+llvm-23.1.7-x86_64-pc-windows-msvc')
for name in ['opt','clang','llc','llvm-as','llvm-config']:
 p=llvm/'bin'/f'{name}.exe'; meta[name]=run([str(p),'--version']);meta['sha256'][str(p)]=hashlib.sha256(p.read_bytes()).hexdigest()
meta['sdk_config']=(llvm/'lib/cmake/llvm/LLVMConfig.cmake').read_text()
(out/'identity-windows.json').write_text(json.dumps(meta,ensure_ascii=False,indent=2),encoding='utf8')
for repo in ['eshard/obfuscator-llvm','bluesadi/Pluto','obfuscator-llvm/obfuscator','emc2314/YANSOllvm','und3ath/xollvm']:
 try:
  req=urllib.request.Request('https://api.github.com/repos/'+repo,headers={'User-Agent':'Xiao-23A-probe'})
  data=urllib.request.urlopen(req,timeout=20).read(); (out/'upstream'/(repo.replace('/','__')+'.json')).write_bytes(data)
 except Exception as e: (out/'upstream'/(repo.replace('/','__')+'.error.txt')).write_text(str(e))

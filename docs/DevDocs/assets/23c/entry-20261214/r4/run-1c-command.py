"""Record serial 1C commands and checkpoint their exit status beside raw logs."""
import json,os,pathlib,subprocess,sys,time
receipt=pathlib.Path(sys.argv[1]);label=sys.argv[2];argv=sys.argv[3:];receipt.mkdir(parents=True,exist_ok=True)
record=dict(argv=argv,cwd=os.getcwd(),status='running',started=time.time(),environment={k:os.environ[k] for k in ['CARGO_BUILD_JOBS','CARGO_TARGET_DIR','CARGO_PROFILE_DEV_OPT_LEVEL','RUST_TEST_THREADS'] if k in os.environ})
path=receipt/(label+'.command.json')
def save():path.write_text(json.dumps(record,indent=2)+'\n',encoding='utf-8')
save()
with (receipt/(label+'.stdout.log')).open('wb') as stdout,(receipt/(label+'.stderr.log')).open('wb') as stderr:
 try:
  result=subprocess.run(argv,stdout=stdout,stderr=stderr)
  record.update(status='success' if result.returncode==0 else 'failed',exit=result.returncode,seconds=time.time()-record['started']);save()
 except BaseException as error:
  record.update(status='interrupted',error=str(error),seconds=time.time()-record['started']);save();raise
print(label+': '+record['status'],flush=True)
sys.exit(result.returncode)

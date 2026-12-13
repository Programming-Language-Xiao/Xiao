"""Re-run actual published matrix executables and preserve byte-level comparison evidence."""
import argparse,hashlib,json,pathlib,subprocess
p=argparse.ArgumentParser()
for key in ["matrix","work","summary"]:p.add_argument("--"+key,required=True)
a=p.parse_args();matrix=json.loads(pathlib.Path(a.matrix).read_text());assert matrix["complete"]
work=pathlib.Path(a.work);goldens={};rows=[]
for original in matrix["records"]:
    name=original["case"];output=work/(name+".exe");fixture=name.split("-O",1)[0];key=(fixture,original["level"])
    row=dict(case=name,code=original["code"],stage=original.get("stage"))
    if original["exit"]==0:
        result=subprocess.run([str(output)],capture_output=True,timeout=30);observed=(result.returncode,result.stdout,result.stderr)
        if not original["passes"]:goldens[key]=observed
        else:assert observed==goldens[key]
        row.update(stdout_hex=result.stdout.hex(),stderr_hex=result.stderr.hex(),runtime_exit=result.returncode,exe_sha256=hashlib.sha256(output.read_bytes()).hexdigest(),golden_equal=True)
    else:
        assert output.read_bytes()==b"old EXE sentinel" and not (work/(name+".ll")).exists()
        row.update(old_preserved=True,no_new_ir=True)
    rows.append(row)
pathlib.Path(a.summary).write_text(json.dumps(dict(records=rows,complete=True,matrix_sha256=hashlib.sha256(pathlib.Path(a.matrix).read_bytes()).hexdigest(),scope="actual-published-executable-rerun"),indent=2)+"\n")

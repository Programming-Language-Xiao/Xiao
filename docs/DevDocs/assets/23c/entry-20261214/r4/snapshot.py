"""Material fixture snapshot from committed Rust source, not user workspace edits."""
import io,tarfile,subprocess,sys
from pathlib import Path
repo,destination=map(Path,sys.argv[1:])
destination.mkdir(parents=True,exist_ok=True)
raw=subprocess.check_output(["git","-C",str(repo),"archive","HEAD","core/rust"])
with tarfile.open(fileobj=io.BytesIO(raw)) as archive:archive.extractall(destination,filter="data")

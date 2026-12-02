python -c "from pathlib import Path
import subprocess
base = Path('core/rust/crates/xiao-runtime/src/numeric_values')
files = [base / name for name in ('binary64.rs', 'random.rs', 'random_tests.rs', 'statistics.rs', 'statistics_tests.rs')]
files.append(Path('docs/DevDocs/assets/20o-b5/entry-20261202-b5b/README.md'))
for path in files:
    result = subprocess.run(['cmd', '/c', 'git', '-c', 'core.autocrlf=false', 'diff', '--no-index', '--check', '--', 'NUL', path.as_posix()], capture_output=True)
    print(path.as_posix(), 'diff-exit=' + str(result.returncode))
    assert result.returncode == 1 and not result.stdout and not result.stderr, (result.stdout, result.stderr)
"

python -c "from pathlib import Path
import re
p = Path('docs/DevDocs/assets/20o-b5/entry-20261202-b5b/logs')
def read(label, part):
    return (p / (label + part)).read_text(encoding='utf-8')
output = read('workspace', '.stdout.log')
rows = re.findall(r'^test result: (?:ok\.|FAILED\.) (\d+) passed; (\d+) failed; (\d+) ignored; \d+ measured; 0 filtered out;', output, re.M)
counts = tuple(sum(map(int, column)) for column in zip(*rows))
assert len(rows) > 100 and counts[1] == 1
assert read('workspace', '.exit').strip() == '101'
assert '--test 20o_b3_carrier' in read('workspace', '.stderr.log')
assert 'stdlib/first:' in output and 'X09-DRIVER-002' in output
print('workspace top-level reports=' + str(len(rows)), 'passed=' + str(counts[0]), 'failed=1 ignored=' + str(counts[2]), 'exit=101')
for label in ('b3-concurrency-exact-retry', 'baseline-b3-concurrency-exact'):
    err = read(label, '.stderr.log')
    assert read(label, '.exit').strip() == '101'
    assert 'stdlib/first:' in err and 'concurrency.rs:205:9' in err and 'X09-DRIVER-002' in err
    print(label, 'exit=101 test=carrier_concurrency_value_boundaries case=stdlib/first code=X09-DRIVER-002')
"

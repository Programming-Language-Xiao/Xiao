python -c "from pathlib import Path
import re
root = Path('docs/DevDocs/assets/20o-b5')
logs = root / 'entry-20261202-b5b/logs'
probe = (root / 'entry-20261202-b5-0/logs/windows.log').read_text(encoding='utf-8')
statistics = {}
for name, sample, mean, median, variance, stddev in re.findall(r'^S exact (\w+) sample=(true|false) mean=(\w+) median=(\w+) variance=(\w+) stddev=(\w+)$', probe, re.M):
    statistics.setdefault(name, {})[sample] = (mean, median, variance, stddev)
stats_expected = [
    'statistics ' + name + ' [' + ', '.join(samples['false'] + samples['true'][2:]) + ']'
    for name, samples in statistics.items()
]
random_expected = list(dict.fromkeys('random seed=' + seed + ' draw=' + draw + ' word=' + word + ' unit=' + unit
    for seed, draw, word, unit in re.findall(r'^R seed=(\d+) draw=(\d+) state=\w+ word=(\w+) unit=(\w+)$', probe, re.M)))
for prefix, win, linux, expected, count in [
    ('statistics ', 'exact-frozen_statistics_vectors_and_permutations', 'linux-exact-statistics-vectors', stats_expected, 8),
    ('random ', 'exact-frozen_random_vectors_and_manifest', 'linux-exact-random-vectors', random_expected, 20),
]:
    windows_rows, linux_rows = ([line for line in (logs / (tag + '.stdout.log')).read_text(encoding='utf-8').splitlines() if line.startswith(prefix)] for tag in (win, linux))
    assert len(windows_rows) == len(linux_rows) == len(expected) == count
    assert windows_rows == linux_rows == expected
    print(prefix.strip(), 'matched_rows=' + str(count), 'platforms=windows-msvc-x64,linux-gnu-x64', 'reference=B5-0')
"

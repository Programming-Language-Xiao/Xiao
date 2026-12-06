python -c "from pathlib import Path
import re
logs = Path('docs/DevDocs/assets/20o-b5/entry-20261202-b5b/logs')
def read(label, suffix):
    return (logs / (label + suffix)).read_text(encoding='utf-8')
def verify_exact(label, name):
    assert read(label, '.exit').strip() == '0', label
    output = read(label, '.stdout.log')
    assert re.search(r'^running 1 test$', output, re.M), label
    assert re.search(r'^test result: ok\. 1 passed; 0 failed; 0 ignored;', output, re.M), label
    assert name in output, (label, name)
    print(label, '1 passed / 0 failed / 0 ignored', 'exit=0')
units = re.findall(r'^(numeric_values::(?:statistics|random)::tests::\w+): test$', read('runtime-test-list', '.stdout.log'), re.M)
assert len(units) == 13
for name in units:
    verify_exact('exact-' + name.split('::')[-1], name)
doc_lines = [line.removesuffix(': test') for line in read('doctest-list', '.stdout.log').splitlines() if 'numeric_values::random::RandomState (line ' in line]
assert len(doc_lines) == 2
for name in doc_lines:
    number = re.search(r'\(line (\d+)\)', name).group(1)
    verify_exact('random-thread-doctest-' + number, name)
for label, name in [
    ('linux-exact-random-vectors', 'numeric_values::random::tests::frozen_random_vectors_and_manifest'),
    ('linux-exact-statistics-vectors', 'numeric_values::statistics::tests::frozen_statistics_vectors_and_permutations'),
    ('maximum-input-release', 'numeric_values::statistics::tests::statistics_maximum_input_checkpoint_pause'),
    ('b1-vm', 'b1_capabilities_have_vm_golden_outputs'),
    ('b1-static-calls', 'public_calls_enforce_every_frozen_parameter_and_require_imports'),
    ('selector-vector', 'seed_sequence_matches_independent_xorshift64_star'),
    ('b4-abi-thread', 'abi::abi_data::tests::data_abi_borrows_and_preserves_output'),
    ('runtime-cancellation-priority', 'abi::abi_env::log_tests::native_log_run_cancellation_precedes_deadline'),
    ('fraction-binary64-regression', 'numeric_values::tests::fraction_float_rounds_exact_binary64_boundaries'),
]:
    verify_exact(label, name)
"

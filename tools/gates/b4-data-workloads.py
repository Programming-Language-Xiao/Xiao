"""B4 JSON/TOML 的定长语料及公开 API 计时窗口。"""

import json
import tomllib


MODULES = ("json", "toml")
OPERATIONS = ("parse", "stringify", "update")
SIZES = tuple(kib * 1024 for kib in (64, 128, 256, 512, 1024))
CALLS_PER_WORKLOAD = {"parse": 1, "stringify": 16, "update": 256}


def cases():
    for operation in OPERATIONS:
        for size in SIZES:
            yield operation, size


def corpus(module, size):
    """返回固定前缀、1 KiB 条目及补齐后的末尾。两种语料均为产品的规范输出。"""
    if module == "json":
        prefix, comma, suffix = '{"items":[', ',', ']}'
    else:
        prefix, comma, suffix = '"items" = [', ', ', ']\n'
    marker = '雪\\"\\n'
    block_start = '"' + marker
    block_end = '"' + comma + 'true' + comma
    block = block_start + 'x' * (1024 - len((block_start + block_end).encode())) + block_end
    tail_start = '"' + marker
    tail_end = '"' + suffix
    tail = tail_start + 'x' * (1024 - len((prefix + tail_start + tail_end).encode())) + tail_end
    return prefix, block, size // 1024 - 1, tail


def workload(module, operation, size):
    def literal(text):
        return json.dumps(text, ensure_ascii=False)

    prefix, block, repeats, tail = corpus(module, size)
    setup = [f'block = {literal(block)}', 'chunks = block']
    # 每一档的重复数均为 2^n-1，依次合并到同一份输入。
    setup += ['chunks = chunks + chunks + block'] * (repeats.bit_length() - 1)
    setup.append(f'text = {literal(prefix)} + chunks + {literal(tail)}')
    if operation == 'parse':
        action = ['value = data.parse(text)']
        correct = 'data.stringify(value) == text'
    else:
        setup.extend(['value = data.parse(text)', 'count = 0'])
        if operation == 'stringify':
            setup.append('encoded = ""')
            call = 'encoded = data.stringify(value)'
            correct = 'encoded == text'
        else:
            setup.extend([
                'items = json.table_get(value, "items")',
                f'index = {repeats // 2 * 2 + 1}',
                'replacement = json.new_bool(false)',
                'updated = items',
            ])
            call = 'updated = json.array_set(items, index, replacement)'
            correct = ('json.array_len(updated) == json.array_len(items) and '
                       'json.as_bool(json.array_get(items, index)) and '
                       'not json.as_bool(json.array_get(updated, index))')
        action = [f'while count < {CALLS_PER_WORKLOAD[operation]}', f'    {call}', '    count = count + 1']
    imports = [f'import std.{module} as data', 'from std.time import monotonic']
    if operation == 'update':
        imports.append('import std.json as json')
    lines = [*imports, *setup, 'first = monotonic("ns")', *action, 'last = monotonic("ns")',
             'print(last - first)', f'print({correct})']
    return '\n'.join(lines) + '\n', 'true'


def self_test(protocol, finished):
    checks = (
        len(MODULES) * len(list(cases())) * len(protocol['seconds_limits']) == 90,
        protocol['independent_processes_per_group'] == 5,
        not finished(1, .05, protocol) and finished(1, .1, protocol),
        not finished(4, .099, protocol) and finished(4, .1, protocol),
        protocol['calls_per_workload'] == CALLS_PER_WORKLOAD,
    )
    if not all(checks):
        raise ValueError('B4 矩阵或校准协议不符')
    for module, decode in (('json', json.loads), ('toml', tomllib.loads)):
        for size in SIZES:
            prefix, block, repeats, tail = corpus(module, size)
            text = prefix + block * repeats + tail
            items = decode(text)['items']
            if (len(text.encode()) != size or len(block.encode()) != 1024
                    or repeats != 2 ** repeats.bit_length() - 1 or len(items) != 2 * repeats + 1
                    or any(item is not True for item in items[1::2]) or not items[-1].startswith('雪"\n')):
                raise ValueError(f'{module}/{size} 语料形状或字节数不符')
    print('test b4_data_performance_protocol ... ok')
    print('test result: ok. 1 passed; 0 failed; 0 ignored; 90 groups / 450 batches')
    return 0

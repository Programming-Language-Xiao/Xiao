"""按 B5-0 规模生成数值性能负载及独立黄金。"""

from decimal import Decimal, localcontext
from functools import lru_cache
import json
from pathlib import Path


FREEZE = "docs/DevDocs/assets/20o-b5/entry-20261202-b5-0/freeze.json"
FROZEN = json.loads((Path(__file__).resolve().parents[2] / FREEZE).read_bytes())
PERFORMANCE = FROZEN["performance"]
MODULES = ("decimal", "fractions", "statistics", "random")
OPERATIONS = {
    "decimal": ("align", "carry"),
    "fractions": ("gcd-coprime", "gcd-shared"),
    "statistics": ("median", "stddev-wide"),
    "random": ("replay",),
}
CALLS_PER_WORKLOAD = {
    "decimal": {"align": 32, "carry": 32, "above-limit": 16},
    "fractions": {"gcd-coprime": 8, "gcd-shared": 32, "above-limit": 16},
    "statistics": {"median": 8, "stddev-wide": 4, "above-limit": 4096},
    "random": {"replay": 1},
}
MAX_FLOAT = "1.7976931348623157e308"
MIN_FLOAT = "5e-324"


def scales(module):
    key = {"statistics": "statistics_items", "random": "random_draws"}.get(module, "numeric_digit_scales")
    return PERFORMANCE[key]


def cases(module):
    for operation in OPERATIONS[module]:
        for size in scales(module):
            yield operation, size
    if module != "random":
        yield "above-limit", scales(module)[-1] + 1


@lru_cache(maxsize=None)
def fraction_parts(case, size):
    lower = 10 ** (size - 1)
    if case == "gcd-shared":
        shared = lower + 7
        return 2 * shared, 3 * shared, "2/3"
    first, second = 1, 1
    while first < lower:
        first, second = second, first + second
    return first, second, f"{first}/{second}"


def array_setup(size, item):
    return ["values = [0.0]", "index = 1", f"while index < {size}",
            f"    array_push(values, {item})", "    index = index + 1"]


def wide_statistics(size):
    setup = [f"values = [{MAX_FLOAT}]", "value = 0.0", "index = 1", f"while index < {size}",
             "    position = index % 4",
             "    if position == 0", f"        array_push(values, {MAX_FLOAT})",
             "    elif position == 1", f"        array_push(values, -{MAX_FLOAT})",
             "    elif position == 2", f"        array_push(values, {MIN_FLOAT})",
             "    else", f"        array_push(values, -{MIN_FLOAT})", "    index = index + 1"]
    with localcontext() as context:
        context.prec = 1600
        high, low = (Decimal.from_float(float(value)) for value in (MAX_FLOAT, MIN_FLOAT))
        expected = float(((high**2 + low**2) / 2).sqrt())
    return setup, ["value = data.stddev(values, false)"], f"value == {expected!r}"


def replay_word(size):
    mask = (1 << 64) - 1
    state = (size * 0x9e3779b97f4a7c15) & mask
    mixed = ((state ^ (state >> 30)) * 0xbf58476d1ce4e5b9) & mask
    mixed = ((mixed ^ (mixed >> 27)) * 0x94d049bb133111eb) & mask
    return mixed ^ (mixed >> 31)


def above_limit(module, size):
    if module == "decimal":
        setup, call = [f'text = "{"9" * size}"'], "data.parse(text)"
    elif module == "fractions":
        setup = [f'lint numerator = {"9" * size}', "denominator = lint(1)"]
        call = "data.make(numerator, denominator)"
    else:
        setup, call = array_setup(size, "0.0"), "data.mean(values)"
    code = "STATISTICS_LIMIT_EXCEEDED" if module == "statistics" else "X06-RUNTIME-033"
    action = ["try", f"    {call}", "catch error as ResourceError", "    failure = error_code(error)"]
    return [*setup, 'failure = ""'], action, f'failure == "{code}"'


def operands(module, case, size):
    if case == "above-limit":
        return above_limit(module, size)
    if module == "decimal":
        scale = size - 1
        digits = ("5" if case == "align" else "9") * size
        right = "2" if case == "align" else f"1e-{scale}"
        expected = f"7.{'5' * scale}" if case == "align" else "10"
        return ([f'left = data.parse("{digits}e-{scale}")', f'right = data.parse("{right}")', "value = left"],
                ["value = data.add(left, right)"], f'data.format(value) == "{expected}"')
    if module == "fractions":
        numerator, denominator, expected = fraction_parts(case, size)
        return ([f"lint numerator = {numerator}", f"lint denominator = {denominator}",
                 "value = data.make(lint(0), lint(1))"],
                ["value = data.make(numerator, denominator)"], f'data.format(value) == "{expected}"')
    if module == "statistics":
        if case == "median":
            # 奇数乘数在二的幂档位上给出置换，含 0 与 size-1。
            return ([*array_setup(size, f"float((index * 1103515245) % {size})"), "value = 0.0"],
                    ["value = data.median(values)"], f"value == {(size - 1) / 2!r}")
        return wide_statistics(size)
    word = replay_word(size)
    setup = ["start = data.seed(lint(0))", "state = start", "replay = start", "index = 0",
             f"lint expected = {word}"]
    action = [f"while index < {size}", "    state = data.next(state)", "    replay = data.next(replay)",
              "    index = index + 1"]
    check = ("data.uint64(state) == expected and data.uint64(replay) == data.uint64(state)"
             " and data.unit_float(state) == data.unit_float(replay) and data.uint64(start) == lint(0)")
    return setup, action, check


def workload(module, case, size):
    setup, action, check = operands(module, case, size)
    calls = CALLS_PER_WORKLOAD[module][case]
    if calls > 1:
        setup.append("sample_index = 0")
        action = [f"while sample_index < {calls}", *(f"    {line}" for line in action),
                  "    sample_index = sample_index + 1"]
    source = [f"import std.{module} as data", "from std.time import monotonic", *setup,
              'first = monotonic("ns")', *action, 'last = monotonic("ns")',
              "print(last - first)", f"print({check})"]
    return "\n".join(source) + "\n", "true"


def self_test(protocol, finished):
    matrix = {module: list(cases(module)) for module in MODULES}
    groups = sum(len(items) for items in matrix.values()) * len(protocol["seconds_limits"])
    assert [len(items) for items in matrix.values()] == [7, 7, 7, 3] and groups == 72
    assert protocol["independent_processes_per_group"] == 5 and protocol["warmup"] == 1
    assert finished(1, .05, protocol) and not finished(2, .05, protocol) and finished(2, .1, protocol)
    assert replay_word(1) == 0xe220a8397b1dcdaf and replay_word(2) == 0x6e789e6aa1b965f4
    for size in scales("fractions"):
        for case in OPERATIONS["fractions"]:
            numerator, denominator, _ = fraction_parts(case, size)
            assert len(str(numerator)) == len(str(denominator)) == size
    print("test b5_numeric_performance_protocol ... ok")
    print("test result: ok. 1 passed; 0 failed; 0 ignored; 72 groups / 360 batches")
    return 0

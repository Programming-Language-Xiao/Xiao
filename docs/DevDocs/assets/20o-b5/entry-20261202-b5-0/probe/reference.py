"""Independently recalculate the tutorial outputs and differential probe vectors."""

import argparse
from decimal import Decimal, ROUND_HALF_EVEN, ROUND_HALF_UP, localcontext
from fractions import Fraction
from math import inf, isqrt, ldexp
from pathlib import Path
import re
from struct import pack, unpack


MASK64 = (1 << 64) - 1
GAMMA = 0x9E3779B97F4A7C15
STATS_CASES = {
    "tutorial": [1.0, 2.0, 3.0],
    "cancel": [1e16, 1.0, -1e16],
    "reordered": [1e16, -1e16, 1.0],
    "tie": [1.0, float.fromhex("0x1.0000000000001p+0")],
    "tiny": [-ldexp(1.0, -1074), ldexp(1.0, -1074)],
    "negative_zero": [-ldexp(1.0, -1074), 0.0],
    "huge": [-float.fromhex("0x1.fffffffffffffp+1023"), float.fromhex("0x1.fffffffffffffp+1023")],
    "constant_huge": [float.fromhex("0x1.fffffffffffffp+1023")] * 2,
}


def bits(value):
    return unpack(">Q", pack(">d", value))[0]


def nearest(value):
    try:
        return float(value) or 0.0
    except OverflowError:
        return -inf if value < 0 else inf


def round_sqrt(value):
    if not value:
        return 0.0
    n, d = value.numerator, value.denominator
    exponent = n.bit_length() - d.bit_length()
    if value < Fraction(2) ** exponent:
        exponent -= 1
    quantum = max(-1074, exponent // 2 - 52)
    scaled = value / Fraction(2) ** (2 * quantum)
    n, d = scaled.numerator, scaled.denominator
    q = isqrt(n // d)
    midpoint = d * (2 * q + 1) ** 2
    if 4 * n > midpoint or (4 * n == midpoint and q % 2):
        q += 1
    try:
        return ldexp(float(q), quantum)
    except OverflowError:
        return inf


def statistics(values, sample):
    values = sorted(map(Fraction.from_float, values))
    count = len(values)
    mean = sum(values) / count
    median = (values[(count - 1) // 2] + values[count // 2]) / 2
    variance = sum((value - mean) ** 2 for value in values) / (count - sample)
    return nearest(mean), nearest(median), nearest(variance), round_sqrt(variance)


def random_vector(seed, draw):
    state = (seed + draw * GAMMA) & MASK64
    word = state
    word = ((word ^ (word >> 30)) * 0xBF58476D1CE4E5B9) & MASK64
    word = ((word ^ (word >> 27)) * 0x94D049BB133111EB) & MASK64
    word ^= word >> 31
    return state, word, bits(ldexp(word >> 11, -53))


def tutorials():
    with localcontext() as context:
        context.prec = 6
        quotient = str(Decimal(1) / 3)
        context.prec = 5
        two_thirds = str(Decimal(2) / 3)
    tie = Decimal("1.245")
    cent = Decimal("0.01")
    signed_fraction = Fraction(6, -8)
    mean, median, variance, _ = statistics([1.0, 2.0, 3.0, 4.0], False)
    _, _, sample_variance, _ = statistics([1.0, 2.0, 3.0], True)
    _, _, _, stddev = statistics([1.0, 3.0], False)
    return {
        "decimal": [
            str((Decimal("1.2500") + Decimal("0.75")).normalize()),
            quotient,
            str(tie.quantize(cent, ROUND_HALF_EVEN)),
            str(tie.quantize(cent, ROUND_HALF_UP)),
            str(Decimal("1.2451").quantize(cent, ROUND_HALF_EVEN)),
            str(Decimal("1.25") == Decimal("1.2500")).lower(),
            "X06-RUNTIME-012",
        ],
        "fractions": [
            str(signed_fraction),
            str(signed_fraction + Fraction(1, 2)),
            two_thirds,
            str(float(Fraction(1, 8))),
            "X06-RUNTIME-013",
        ],
        "statistics": [
            *(format(value, "g") for value in (mean, median, variance, sample_variance, stddev)),
            "STATISTICS_EMPTY",
            "X06-RUNTIME-012",
        ],
        "random": [
            "splitmix64-v1",
            str(random_vector(0, 1)[1]),
            str(random_vector(0, 2)[1]),
            str(random_vector(0, 1)[2] == random_vector(0, 1)[2]).lower(),
            "X06-RUNTIME-012",
        ],
    }


def semantic_runs(path):
    contents = path.read_text(encoding="utf-8")
    assert re.findall(r"^\[exit (\d+)\]$", contents, re.M) == ["0"] * 5, path
    return [
        [line for line in section.splitlines() if line.startswith(("D ", "F ", "S ", "R "))]
        for section in re.findall(r"\[stdout\]\n(.*?)\[stderr\]", contents, re.S)
        if "D host_default=" in section
    ]


def run_checks(entry):
    logs = entry / "logs"
    windows = semantic_runs(logs / "windows.log")
    linux = semantic_runs(logs / "linux-wsl.log")
    assert len(windows) == len(linux) == 2
    assert windows[0] == windows[1] == linux[0] == linux[1]
    print(f"semantic_lines={len(windows[0])} editions=windows_default,windows_soft,linux_default,linux_soft")

    lines = set(windows[0])
    for seed in (0, 1, 7, GAMMA, MASK64):
        for draw in range(1, 5):
            state, word, unit = random_vector(seed, draw)
            assert f"R seed={seed} draw={draw} state={state:016x} word={word:016x} unit={unit:016x}" in lines
    for name, values in STATS_CASES.items():
        for sample in (False, True):
            mean, median, variance, stddev = map(bits, statistics(values, sample))
            assert (
                f"S exact {name} sample={str(sample).lower()} mean={mean:016x} median={median:016x} "
                f"variance={variance:016x} stddev={stddev:016x}"
            ) in lines
    assert "F component_f64_fails=true exact_ratio=3ff0000000000000" in lines
    assert "D double_round direct=1.25 twice=1.24" in lines
    print("independent_vectors=20_random+16_statistics; fraction_and_decimal_counterexamples=2")

    override = semantic_runs(logs / "windows-decimal-env.log")
    assert len(override) == 2
    for explicit, default in zip(override, windows):
        assert "precision: 7, rounding: HalfUp" in explicit[0] and explicit[0].endswith("0.3333333")
        assert "precision: 100, rounding: HalfEven" in default[0]
        assert explicit[1:] == default[1:]
    print("decimal_build_environment_override=matched")

    for module, lines in tutorials().items():
        path = entry / "candidates/tests/fixtures/docs" / module / "tutorial.stdout"
        assert path.read_bytes() == ("\n".join(lines) + "\n").encode(), path
        print(f"tutorial_golden={module} stdout_lines={len(lines)}")


if __name__ == "__main__":
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--entry", type=Path, default=Path(__file__).resolve().parents[1])
    run_checks(parser.parse_args().entry)

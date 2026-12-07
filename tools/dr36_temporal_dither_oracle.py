"""DR XXXVI #709: independent ordered-dither / temporal sensitivity oracle.

This is NOT a reconstruction of CS_TAA2_Resolve. The dither table is from
Milkhaus-tech's report; history blend and motion tests are synthetic models.
No title shaders, constants or rendering behavior are modified.
"""
import argparse
import csv
from fractions import Fraction

PACKED = 0x18476352


def threshold_tenths(x, y, frame):
    idx = (x % 3 + 3 * (y % 3) + frame) % 9
    entry = 9 if idx == 0 else (PACKED >> (4 * (idx - 1))) & 15
    return 10 - entry


def survives(x, y, frame, alpha):
    return int(alpha >= Fraction(threshold_tenths(x, y, frame), 10))


def trajectory(alpha, x, y, dx, dy, frames=9):
    return [survives(x + dx * t, y + dy * t, t, alpha) for t in range(frames)]


def exponential(samples, history_weight):
    history = Fraction(samples[0])
    for current in samples[1:]:
        history = history * history_weight + Fraction(current) * (1 - history_weight)
    return history


def spread(values):
    return max(values) - min(values)


def synthetic():
    assert sorted(threshold_tenths(0, 0, f) for f in range(9)) == list(range(1, 10))
    for tenth in range(11):
        alpha = Fraction(tenth, 10)
        expected = min(tenth, 9)
        for y in range(3):
            for x in range(3):
                assert sum(trajectory(alpha, x, y, 0, 0)) == expected
        for f in range(9):
            assert sum(survives(x, y, f, alpha) for y in range(3) for x in range(3)) == expected
    # A full equal-weight cycle converges at static pixels; short or weighted
    # histories can leave a grid even when the phase and coverage are exact.
    alpha = Fraction(1, 2)
    for frames in (1, 3, 9, 18):
        for dx, dy in ((0, 0), (1, 0), (0, 1), (1, 1), (0, -1)):
            paths = [trajectory(alpha, x, y, dx, dy, frames) for y in range(3) for x in range(3)]
            uniform = [Fraction(sum(p), frames) for p in paths]
            ema = [exponential(p, Fraction(9, 10)) for p in paths]
            if frames % 9 == 0 and dx == dy == 0:
                assert spread(uniform) == 0
            print(f"DR36_DITHER_MODEL frames={frames} motion={dx},{dy} uniform_spread={float(spread(uniform)):.8f} ema_spread={float(spread(ema)):.8f}")
    # Disocclusion is a rejection control, not a proposed change to title TAA.
    current, old = Fraction(1, 5), Fraction(4, 5)
    assert exponential([old, current], Fraction(0)) == current
    assert exponential([old, current], Fraction(1)) == old
    # Gradual alpha coverage must remain nondecreasing across all 11 levels.
    assert [sum(trajectory(Fraction(i, 10), 0, 0, 0, 0)) for i in range(11)] == [0,1,2,3,4,5,6,7,8,9,9]
    print("DR36_DITHER_EXACT 891 static cell/phase/alpha checks + 99 frame coverage checks; no title shader rewritten")


def trace(path):
    # Sanitized per-sample data exported from an actual capture. No inferred
    # inputs. Only the ordered-dither coverage comparison is an exact oracle;
    # resolve weighting below is a diagnostic residual for a simple blend.
    required = {"frame", "x", "y", "alpha", "coverage", "history_valid",
                "history_weight", "history", "current", "resolved",
                "motion_x", "motion_y", "jitter_x", "jitter_y"}
    mismatches = 0
    count = 0
    residual = Fraction(0)
    phases = set()
    with open(path, newline="", encoding="utf-8") as file:
        reader = csv.DictReader(file)
        if not required.issubset(reader.fieldnames or []):
            raise ValueError(f"missing trace fields: {required - set(reader.fieldnames or [])}")
        for row in reader:
            f, x, y = (int(row[k]) for k in ("frame", "x", "y"))
            alpha = Fraction(row["alpha"])
            actual = int(row["coverage"])
            valid = int(row["history_valid"])
            assert 0 <= alpha <= 1 and actual in (0, 1) and valid in (0, 1)
            phases.add(f % 9)
            # Exact ties require original float arithmetic and comparison bits.
            threshold = Fraction(threshold_tenths(x, y, f), 10)
            if alpha != threshold:
                count += 1
                mismatches += actual != survives(x, y, f, alpha)
            weight = Fraction(row["history_weight"]) if valid else Fraction(0)
            assert 0 <= weight <= 1
            for key in ("motion_x", "motion_y", "jitter_x", "jitter_y"):
                Fraction(row[key])
            expected = weight * Fraction(row["history"]) + (1-weight) * Fraction(row["current"])
            residual = max(residual, abs(Fraction(row["resolved"]) - expected))
    print(f"DR36_CAPTURE_ORDERED samples={count} mismatches={mismatches} phases={sorted(phases)} simple_blend_max_residual={float(residual):.8f}")
    # A blend residual alone does not establish a translation fault:
    # neighborhood clamp, exposure, filters, motion and rejection may differ.
    if not count or mismatches:
        raise SystemExit(1)


if __name__ == "__main__":
    parser = argparse.ArgumentParser()
    parser.add_argument("--trace", help="sanitized actual ordered-dither/resolve sample CSV")
    args = parser.parse_args()
    synthetic()
    if args.trace:
        trace(args.trace)

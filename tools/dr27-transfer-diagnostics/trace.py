import argparse
import json
import re
from pathlib import Path

FAMILY = re.compile(r"Queue family \[(\d+)\]: flags (.*?), count (\d+), timestamp bits (\d+), image transfer granularity (.*?)\.")
SELECT = re.compile(r"Using queue family (\d+) for (direct|compute|copy) command queues\.")

def audit(log):
    families, selected = {}, {}
    for line in log.splitlines():
        if m := FAMILY.search(line):
            idx, flags, count, bits, granularity = m.groups()
            value = dict(flags=flags, count=int(count), timestamp_bits=int(bits), granularity=granularity)
            if int(idx) in families and families[int(idx)] != value:
                raise ValueError("ambiguous device/family enumeration; isolate one device")
            families[int(idx)] = value
        if m := SELECT.search(line):
            idx, role = m.groups()
            if role in selected and selected[role] != int(idx):
                raise ValueError("multiple devices/routes in trace")
            selected[role] = int(idx)
    if set(selected) != {"direct", "compute", "copy"} or any(i not in families for i in selected.values()):
        raise ValueError("missing queue-selection trace or selected family properties")
    copy = families[selected["copy"]]
    flags = copy["flags"].upper()
    distinct = selected["copy"] not in (selected["direct"], selected["compute"])
    pure = "TRANSFER" in flags and "GRAPHICS" not in flags and "COMPUTE" not in flags
    return dict(selected=selected, families=families, dedicated_transfer_selected=distinct and pure,
                copy_timestamp_bits=copy["timestamp_bits"],
                physical_engine_verified=False)

def self_test():
    lines = """Queue family [0]: flags GRAPHICS|COMPUTE|TRANSFER, count 1, timestamp bits 64, image transfer granularity (1,1,1).
Queue family [1]: flags TRANSFER, count 2, timestamp bits 32, image transfer granularity (1,1,1).
Using queue family 0 for direct command queues.
Using queue family 0 for compute command queues.
Using queue family 1 for copy command queues."""
    assert audit(lines)["dedicated_transfer_selected"]
    assert not audit(lines.replace("family 1 for copy", "family 0 for copy"))["dedicated_transfer_selected"]
    for bad in (lines.splitlines()[0], lines + "\nUsing queue family 0 for copy command queues."):
        try:
            audit(bad)
        except ValueError:
            continue
        raise AssertionError("ambiguous trace accepted")

if __name__ == "__main__":
    parser = argparse.ArgumentParser()
    parser.add_argument("trace", nargs="?")
    parser.add_argument("--self-test", action="store_true")
    args = parser.parse_args()
    if args.self_test:
        self_test()
    if args.trace:
        print(json.dumps(audit(Path(args.trace).read_text(errors="replace")), indent=2))
    if not args.self_test and not args.trace:
        parser.error("trace required")

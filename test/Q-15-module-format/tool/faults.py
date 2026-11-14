"""The judge is tested: faults are planted in the translator on purpose, and
the proofs of prove.py must fail for each.

    python -I tool/faults.py

The last fault is made the same way in both directions. There and back
cannot see such a fault - shown here, not hidden. It is seen only when
another program reads the documents: the compiler of step 3, whose results
must be the reference calculator's.
"""

from __future__ import annotations

import contextlib
import io
import sys
import tempfile
from pathlib import Path

sys.path.insert(0, str(Path(__file__).resolve().parent))

import prove                  # noqa: E402
import from_notation as F     # noqa: E402
import to_notation as N       # noqa: E402


def run() -> tuple[str, list[str]]:
    """The verdict of the proofs, and the proofs that found a difference."""
    out = io.StringIO()
    with tempfile.TemporaryDirectory() as folder, contextlib.redirect_stdout(out):
        sys.argv = ["prove.py", folder]
        sys.stdout.reconfigure = lambda **_: None
        prove.main()
    lines = out.getvalue().splitlines()
    found = [x for x in lines if x[:2] in ("1.", "2.", "3.", "4.", "5.", "6.", "7.") and not x.endswith(": 0")]
    return next(x for x in lines if x.startswith("RESULT")), found


@contextlib.contextmanager
def patched(module, name, new):
    old = getattr(module, name)
    setattr(module, name, new(old))
    try:
        yield
    finally:
        setattr(module, name, old)


def no_required(old):
    def document(m, module_set):
        doc = old(m, module_set)
        for properties in doc.get("applies_to", {}).values():
            for p in properties.values():
                p.pop("required", None)
        return doc
    return document


def utc_always(old):
    return lambda t: old(t)[:19] + "+00:00" if "T" in old(t) else old(t)


def percent_not_divided(old):
    def value(x):
        result = old(x)
        if "percent" in result:
            result["percent"] = F.number_text(x.value)
        return result
    return value


def swapped_in(old):
    def tree(n):
        result = old(n)
        if result.get("op") == "subtract":
            result["a"], result["b"] = result["b"], result["a"]
        return result
    return tree


def swapped_out(old):
    return lambda n: old({**n, "a": n["b"], "b": n["a"]} if n["op"] == "subtract" else n)


FAULTS = [
    ("a minus stored as a plus", [(F, "BINARY", lambda old: {**old, "−": "add"})], "FAIL"),
    ("'required' dropped from applies to", [(F, "_document", no_required)], "FAIL"),
    ("the power of a unit loses its sign (IDR/day becomes IDR·day)",
     [(F, "powers", lambda old: lambda unit: {k: v.lstrip("-") for k, v in old(unit).items()})], "FAIL"),
    ("the zone of an instant lost (always +00:00)", [(F, "time_text", utc_always)], "FAIL"),
    ("a correction stored as a replacement",
     [(F, "KIND_WORDS", lambda old: {**old, "corrects": "replacement"})], "FAIL"),
    ("a percent not divided by 100", [(F, "value", percent_not_divided)], "FAIL"),
    ("the two sides of a minus swapped, the same way in both directions",
     [(F, "tree", swapped_in), (N, "_formula", swapped_out)], "PASS"),
]


def main() -> int:
    real_stdout = sys.stdout
    wrong = 0
    for what, patches, expected in FAULTS:
        with contextlib.ExitStack() as stack:
            for module, name, new in patches:
                stack.enter_context(patched(module, name, new))
            try:
                verdict, found = run()
            except Exception as e:  # a fault may also stop the translation, which is a catch
                verdict, found = "RESULT: FAIL", [f"stopped: {type(e).__name__}: {str(e)[:80]}"]
        sys.stdout = real_stdout
        ok = verdict.startswith("RESULT: " + expected)
        wrong += not ok
        print(f"{'as expected' if ok else 'NOT AS EXPECTED'}: {what} -> {verdict}")
        for x in found:
            print(f"    {x}")
    print(f"\nRESULT: {'PASS' if not wrong else 'FAIL'} ({len(FAULTS)} faults planted, {wrong} not as expected)")
    return 1 if wrong else 0


if __name__ == "__main__":
    sys.exit(main())

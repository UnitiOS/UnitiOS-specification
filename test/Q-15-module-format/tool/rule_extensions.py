"""The proofs of the check Q-15-module-format, for the extensions of the rule
language.

    python -I -X utf8 tool/rule_extensions.py

The new operations are written as the core operations are, so they have a
notation, and there is a "there and back". What is proved here:

  R1. well formed      every sample document passes the check of its form
  R2. one writing      another order of keys and other spacing: the same
                       fingerprint
  R3. there and back   the document, written in the notation and read again,
                       is the same document
  R4. the examples     every example gives the result it states, run by the
                       standard's reference calculator with the stand-in for
                       the new operations
  R5. the judge        a fault planted in a document makes an example fail;
                       so does every result changed
  R6. not well formed  a document that breaks a rule of form of the
                       extensions is refused; a half-done draft is not
  R7. not the standard's
                       the reference calculator alone, without the stand-in,
                       runs none of these documents to the end: an extension
                       never passes for the standard
  R8. the standard untouched
                       with the stand-in in place, every example of the
                       standard's own cases has the status it had without it

`extensions.py` is a stand-in for the evaluator, which is not designed in
code yet: it adds the new operations to the reference calculator in this
process, and changes no file of the standard. The mark `ordered` and the
system's parts of an action have no notation; they reach the stand-in
through a side table.
"""

from __future__ import annotations

import collections
import copy
import json
import random
import sys
from pathlib import Path

HERE = Path(__file__).resolve().parent
sys.path.insert(0, str(HERE))

import document as D          # noqa: E402
import extensions as X        # noqa: E402
import from_notation as F     # noqa: E402
import to_notation as N       # noqa: E402
from calculator.examples import run_all              # noqa: E402
from calculator.module_set import ModuleSet           # noqa: E402
from prove import FILES, LIBRARY, shuffled, with_wrong_results  # noqa: E402

SAMPLES = sorted((HERE.parents[2] / "spec" / "conformance" / "module-text" / "rules").glob("*.json"))
ACTION_PARTS = ("action_kind", "task", "on_behalf_of")

_library = None


def library() -> list:
    global _library
    if _library is None:
        _library = [m for f in sorted((F.REFERENCE.parent / "content").rglob("*.md"))
                    for m in F.read(f.read_text(encoding="utf-8"), markdown=True)]
    return _library


# --- What the notation cannot say ------------------------------------------

def as_the_notation_allows(doc: dict) -> tuple[dict, dict]:
    """The document with the parts that have no notation taken out, and those
    parts: the kinds of action, the mark `ordered`, and the system's parts of
    the action of an example."""
    doc = copy.deepcopy(doc)
    side = {"ordered": {}, "kinds": set(), "actions": {}, "cards": {}, "marks": []}
    for name, c in list(doc.get("content", {}).items()):
        if c["form"] == "action_kind":
            side["kinds"].add(name)
            side["cards"][name] = doc["content"].pop(name)
        elif c["form"] == "choice_list" and c.pop("ordered", False):
            side["ordered"][f"{doc['module']}/{name}"] = list(c.get("choices", []))
            side["marks"].append(name)
        elif c["form"] == "example" and isinstance(c.get("action"), dict):
            stated = {k: c["action"].pop(k) for k in ACTION_PARTS if k in c["action"]}
            if stated:
                side["actions"][f"{doc['module']}/{name}"] = {
                    ("kind" if k == "action_kind" else k): v for k, v in stated.items()}
    return doc, side


def put_back(doc: dict, side: dict) -> dict:
    doc = copy.deepcopy(doc)
    doc["content"].update(copy.deepcopy(side["cards"]))
    for name in side["marks"]:
        doc["content"][name]["ordered"] = True
    for address, stated in side["actions"].items():
        action = doc["content"][address.rpartition("/")[2]]["action"]
        action.update({("action_kind" if k == "kind" else k): v for k, v in stated.items()})
    return doc


def meaning(doc: dict) -> bytes:
    """Everything of a document but the forms it states."""
    return D.canonical({k: v for k, v in doc.items() if k != "forms"})


def read(doc: dict) -> tuple[list, dict]:
    """The modules of the reader, from the notation of a document."""
    plain, side = as_the_notation_allows(doc)
    return F.read(N.module(plain), markdown=False), side


def judged(doc: dict) -> dict[str, tuple[str, str]]:
    """Status and detail of every example, by the reference calculator with
    the stand-in."""
    modules, side = read(doc)
    for key in ("ordered", "kinds", "actions"):
        X.SIDE[key].clear()
        X.SIDE[key].update(side[key])
    return {r.example.rpartition("/")[2]: (r.status, r.detail or "")
            for r in run_all(ModuleSet(modules + library()))
            if r.example.rpartition("/")[0] == doc["module"]}


def examples(doc: dict) -> list[str]:
    return [name for name, c in doc["content"].items() if c["form"] == "example"]


# --- Faults planted --------------------------------------------------------

def calls(x, name):
    """Every call of the operation `name` below `x`."""
    if isinstance(x, dict):
        if x.get("op") == "call" and x.get("name") == name:
            yield x
        for v in x.values():
            yield from calls(v, name)
    elif isinstance(x, list):
        for v in x:
            yield from calls(v, name)


def gets(x, name):
    if isinstance(x, dict):
        if x.get("op") == "get" and x.get("name") == name:
            yield x
        for v in x.values():
            yield from gets(v, name)
    elif isinstance(x, list):
        for v in x:
            yield from gets(v, name)


def number(text: str) -> dict:
    return {"op": "value", "value": {"number": text}}


def first(doc, card, name):
    return next(calls(doc["content"][card]["formula"], name))


def _limit(card, text):
    def plant(doc):
        first(doc, card, "iterate")["named"]["limit"] = number(text)
    return plant


def _initial_two(doc):
    first(doc, "months_to_repay_without_interest", "iterate")["named"]["initial"] = number("2")


def _cut_count(doc):
    first(doc, "document_number", "cut")["named"]["count"] = number("3")


def _cut_from(doc):
    first(doc, "document_number", "cut")["named"]["from"] = number("2")


def _join_with(doc):
    first(doc, "document_number", "join")["named"]["with"] = {"op": "value", "value": {"text": "/"}}


def _contains_swapped(doc):
    first(doc, "is_export", "contains")["args"].reverse()


def _length_of_another(doc):
    first(doc, "reference_length", "length")["args"][0]["name"] = "tax_number"


def _rename(card, old, new):
    def plant(doc):
        first(doc, card, old)["name"] = new
    return plant


def _root_degree(doc):
    first(doc, "side", "root")["args"][1] = number("3")


def _precision(card, name, text, unit=None):
    def plant(doc):
        value = {"number": text}
        if unit:
            value["unit"] = unit
        first(doc, card, name)["named"]["to"] = {"op": "value", "value": value}
    return plant


def _no_descending(doc):
    del first(doc, "cost_of_issues_last_in", "fold")["named"]["descending"]


def _descending_added(doc):
    first(doc, "cost_of_issues_first_in", "fold")["named"]["descending"] = {
        "op": "value", "value": {"yes_no": True}}


def _action_part(card, old, new):
    def plant(doc):
        for node in list(gets(doc["content"][card]["formula"], old)):
            node["name"] = new
    return plant


def _not_ordered(doc):
    del doc["content"]["Position"]["ordered"]


def _order_reversed(doc):
    doc["content"]["Position"]["choices"].reverse()


def _no_kind_named(doc):
    del doc["content"]["approved_through_its_kind"]["action"]["action_kind"]


def _another_person(doc):
    doc["content"]["agent_for_a_director"]["action"]["on_behalf_of"] = "sam"


def _no_task(doc):
    del doc["content"]["agent_for_staff"]["action"]["task"]


FAULTS = [
    ("demo/loan", "the limit of steps lowered from 30 to 10", _limit("monthly_rate", "10")),
    ("demo/loan", "the limit of steps raised from 10 to 30", _limit("monthly_rate_in_ten_steps", "30")),
    ("demo/loan", "the starting state 2, not 1", _initial_two),
    ("demo/documents", "cut takes 3 characters, not 4", _cut_count),
    ("demo/documents", "cut starts at 2, not 1", _cut_from),
    ("demo/documents", "join with a slash, not a dash", _join_with),
    ("demo/documents", "the two sides of contains swapped", _contains_swapped),
    ("demo/documents", "the length of another property", _length_of_another),
    ("demo/documents", "length stored as contains", _rename("tax_number_has_16_characters", "length", "contains")),
    ("demo/geo", "a sine stored as a cosine", _rename("half_chord", "sin", "cos")),
    ("demo/geo", "an arc tangent stored as a sine", _rename("distance", "atan", "sin")),
    ("demo/geo", "the square root stored as the third root", _root_degree),
    ("demo/geo", "the precision of a root 0.1 m, not 0.01 m", _precision("side", "root", "0.1", {"m": "1"})),
    ("demo/geo", "the precision of pi 0.01", _precision("radians", "pi", "0.01")),
    ("demo/growth", "an exponent stored as a logarithm", _rename("value_with_continuous_interest", "exp", "ln")),
    ("demo/growth", "the precision of a logarithm 0.1", _precision("years_to_double", "ln", "0.1")),
    ("demo/growth", "a logarithm stored as an exponent", _rename("logarithm_of_the_rate", "ln", "exp")),
    ("demo/stock", "'descending' dropped", _no_descending),
    ("demo/stock", "'descending' added", _descending_added),
    ("demo/stock", "a filter stored as each", _rename("days_with_several_receipts", "filter", "each")),
    ("demo/approval", "the kind of the action read as its actor", _action_part("approved_only_through_its_kind", "kind", "actor")),
    ("demo/approval", "'on behalf of' read as the actor", _action_part("agent_approves_for_a_manager", "on_behalf_of", "actor")),
    ("demo/approval", "the task read as the approver", _action_part("agent_approves_for_a_manager", "task", "approver")),
    ("demo/approval", "the mark 'ordered' dropped", _not_ordered),
    ("demo/approval", "the order of the choices reversed", _order_reversed),
    ("demo/approval", "an example names no kind of action", _no_kind_named),
    ("demo/approval", "an example acts on behalf of another person", _another_person),
    ("demo/approval", "an example names no task", _no_task),
]


def caught(doc: dict) -> bool:
    """Some example does not pass, or the document cannot be run at all."""
    try:
        return any(status != "passed" for status, _ in judged(doc).values())
    except Exception:
        return True


# --- Not well formed -------------------------------------------------------

def _rule(formula: str, forms: str = '"iterate":"1",') -> str:
    return ('{"module":"a/b","version":"v1","forms":{"module":"1","helper":"1","formula":"1",' + forms.rstrip(",")
            + '},"content":{"r":{"form":"helper","formula":' + formula + '}}}')


ONE = '{"op":"value","value":{"number":"1"}}'
ITERATE = '{"op":"call","name":"iterate","args":[],"named":{"initial":' + ONE + ',"limit":%s}}'
NOT_WELL_FORMED = [
    ("an extension used and not stated", _rule(ITERATE % ONE, "")),
    ("an extension stated in a version this reader does not know", _rule(ITERATE % ONE, '"iterate":"2"')),
    ("an operation no form knows", _rule('{"op":"call","name":"sqrt","args":[' + ONE + ']}', "")),
    ("a limit of steps that is computed, not written",
     _rule(ITERATE % '{"op":"get","name":"n","from":{"op":"this"}}')),
    ("a limit of steps with a unit",
     _rule(ITERATE % '{"op":"value","value":{"number":"5","unit":{"day":"1"}}}')),
    ("a limit of steps of zero", _rule(ITERATE % '{"op":"value","value":{"number":"0"}}')),
    ("a limit of steps that is not whole", _rule(ITERATE % '{"op":"value","value":{"number":"2.5"}}')),
    ("a precision that is computed, not written",
     _rule('{"op":"call","name":"ln","args":[' + ONE + '],"named":{"to":{"op":"this"}}}', '"functions":"1"')),
    ("a precision of zero",
     _rule('{"op":"call","name":"ln","args":[' + ONE + '],"named":{"to":{"op":"value","value":{"number":"0"}}}}',
           '"functions":"1"')),
    ("'descending: no' written out",
     _rule('{"op":"call","name":"fold","args":[{"op":"this"}],"named":{"descending":'
           '{"op":"value","value":{"yes_no":false}}}}', '"order_and_filter":"1"')),
    ("'descending' used and its form not stated",
     _rule('{"op":"call","name":"fold","args":[{"op":"this"}],"named":{"descending":'
           '{"op":"value","value":{"yes_no":true}}}}', "")),
    ("a part of the action read and its form not stated",
     _rule('{"op":"get","name":"kind","from":{"op":"this_action"}}', "")),
    ("an open list marked ordered",
     '{"module":"a/b","version":"v1","forms":{"module":"1","choice_list":"1","ordered_choices":"1"},'
     '"content":{"L":{"form":"choice_list","kind":"open","ordered":true}}}'),
    ("'ordered: no' written out",
     '{"module":"a/b","version":"v1","forms":{"module":"1","choice_list":"1","ordered_choices":"1"},'
     '"content":{"L":{"form":"choice_list","kind":"closed","ordered":false}}}'),
    ("a list marked ordered and the form not stated",
     '{"module":"a/b","version":"v1","forms":{"module":"1","choice_list":"1"},'
     '"content":{"L":{"form":"choice_list","kind":"closed","ordered":true}}}'),
    ("the task of an action stated and the form not stated",
     '{"module":"a/b","version":"v1","forms":{"module":"1","example":"1"},'
     '"content":{"e":{"form":"example","action":{"task":"t1"}}}}'),
]
HALF_DONE = _rule('{"op":"call","name":"iterate","args":[],"named":{"initial":' + ONE + '}}')


# --- The standard's own cases ----------------------------------------------

def standard_statuses() -> dict:
    """Every example of the standard's cases and content, file by file, as
    the proofs of the standard's forms run them."""
    read_files = {f: F.read(f.read_text(encoding="utf-8"), markdown=True) for f in FILES}
    result = {}
    for f in FILES:
        other = [m for p in LIBRARY if p != f for m in read_files[p]]
        for r in run_all(ModuleSet(read_files[f] + other)):
            result[(f.name, r.example, r.version)] = (r.status, r.detail or "")
    return result


def main() -> int:
    sys.stdout.reconfigure(encoding="utf-8")
    rng = random.Random(20261114)
    count = collections.Counter()
    different = collections.Counter()
    docs = [D.load(f.read_text(encoding="utf-8")) for f in SAMPLES]

    # R7 and the first half of R8 come first: the stand-in is not yet in place.
    before = standard_statuses()
    for d in docs:
        try:
            plain, _ = as_the_notation_allows(d)
            modules = F.read(N.module(plain), markdown=False)
            statuses = [r.status for r in run_all(ModuleSet(modules + library()))
                        if r.example.rpartition("/")[0] == d["module"]]
            alone = bool(statuses) and all(s == "passed" for s in statuses)
        except Exception:
            alone = False
        different["R7. run to the end by the reference calculator alone"] += alone

    X.install()

    for f, d in zip(SAMPLES, docs):
        count["documents"] += 1
        for c in d["content"].values():
            count["cards: " + c["form"]] += 1
        for form in sorted(set(d["forms"]) & set(D.EXTENSION_FORMS)):
            count["documents that state the form " + form] += 1
        for name in D.EXTENSION_OF:
            count["calls of " + name] += sum(1 for _ in calls(d["content"], name))
        # The view in the notation, for people to read.
        out = HERE.parent / "out" / "rules"
        out.mkdir(parents=True, exist_ok=True)
        (out / (f.stem + ".uniti")).write_text(N.module(as_the_notation_allows(d)[0]), encoding="utf-8", newline="\n")
        # R1
        problems = D.check(d)
        different["R1. not well formed"] += bool(problems)
        for p in problems[:5]:
            print(f"  NOT WELL FORMED {f.name}: {p}")
        # R2
        other = json.dumps(shuffled(d, rng), indent=rng.choice([None, 1, 7]),
                           ensure_ascii=rng.choice([True, False]))
        same = (D.fingerprint(D.load(other)) == D.fingerprint(d)
                and D.fingerprint(D.load(D.pretty(d))) == D.fingerprint(d))
        different["R2. fingerprint differs in another writing"] += not same
        # R3
        modules, side = read(d)
        again = put_back(F.document(modules[0], ModuleSet(modules + library())), side)
        if meaning(again) != meaning(d):
            different["R3. not the same document there and back"] += 1
            print(f"  NOT THE SAME THERE AND BACK {f.name}")
        else:
            different["R3. not the same document there and back"] += 0
        # R4
        results = judged(d)
        for name in examples(d):
            status, detail = results.get(name, ("not run", ""))
            count["examples"] += 1
            count["examples: " + status] += 1
            if status != "passed":
                different["R4. example failed"] += 1
                print(f"  EXAMPLE {status.upper()} {d['module']} {name}: {detail}")
        different["R4. example failed"] += 0
        # R5, the second half: every result changed
        for name in examples(d):
            one = copy.deepcopy(d)
            wrong = with_wrong_results({"content": {name: copy.deepcopy(d["content"][name])}})
            one["content"][name] = wrong["content"][name]
            count["results changed"] += 1
            try:
                unseen = judged(one).get(name, ("failed", ""))[0] == "passed"
            except Exception:
                unseen = False
            different["R5. changed result not caught"] += unseen

    # R5, the first half: faults planted in the documents
    by_module = {d["module"]: d for d in docs}
    for module, what, plant in FAULTS:
        spoiled = copy.deepcopy(by_module[module])
        plant(spoiled)
        count["faults planted"] += 1
        if meaning(spoiled) == meaning(by_module[module]):
            print(f"  FAULT CHANGED NOTHING {module}: {what}")
            different["R5. fault not caught"] += 1
        elif not caught(spoiled):
            print(f"  FAULT NOT CAUGHT {module}: {what}")
            different["R5. fault not caught"] += 1
    different["R5. fault not caught"] += 0

    # R6
    for what, text in NOT_WELL_FORMED:
        count["not well formed, tried"] += 1
        try:
            accepted = not D.check(D.load(text))
        except D.DocumentError:
            accepted = False
        if accepted:
            print(f"  ACCEPTED, THOUGH NOT WELL FORMED: {what}")
        different["R6. not well formed, yet accepted"] += accepted
    problems = D.check(D.load(HALF_DONE))
    different["R6. half-done draft refused"] += bool(problems)
    for p in problems:
        print(f"  HALF-DONE DRAFT REFUSED: {p}")

    # R8
    after = standard_statuses()
    count["examples of the standard's cases, run twice"] = len(before)
    different["R8. an example of the standard changed its status"] += sum(
        1 for k in set(before) | set(after) if before.get(k) != after.get(k))

    for k in sorted(count):
        print(f"{k}: {count[k]}")
    print()
    total = 0
    for k in sorted(different):
        print(f"{k}: {different[k]}")
        total += different[k]
    print()
    print(f"RESULT: {'PASS' if total == 0 else 'FAIL'} ({total} differences)")
    return 0 if total == 0 else 1


if __name__ == "__main__":
    sys.exit(main())

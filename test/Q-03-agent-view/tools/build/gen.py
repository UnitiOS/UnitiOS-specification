"""Turn a compact domain spec into the standard's reference notation, full form."""
import textwrap


def _parts(en, id_, definition, extra=()):
    out = ["  label.en       " + en, "  label.id       " + id_]
    for line in textwrap.wrap(definition, 70):
        out.append(("  definition.en  " if line is textwrap.wrap(definition, 70)[0] else "                 ") + line)
    # textwrap returns new strings each call; redo cleanly
    out = ["  label.en       " + en, "  label.id       " + id_]
    lines = textwrap.wrap(definition, 70)
    out.append("  definition.en  " + lines[0])
    out += ["                 " + l for l in lines[1:]]
    out += list(extra)
    return out


def notation(spec):
    L = ["module " + spec["module"]]
    for u in spec.get("uses", []):
        L.append("  uses " + u)
    L.append("")
    for name, en, id_, d in spec["concepts"]:
        L.append("concept " + name)
        L += _parts(en, id_, d)
        L.append("")
    for name, choices, en, id_, d in spec.get("choice_lists", []):
        L.append("choice_list %s, closed" % name)
        L += _parts(en, id_, d)
        L.append("  choices:")
        L += ["    " + c for c in choices]
        L.append("")
    for p in spec["properties"]:
        name, typ, en, id_, d = p[:5]
        personal = p[5] if len(p) > 5 else False
        L.append("property %s : %s" % (name, typ))
        L += _parts(en, id_, d, ["  personal       " + ("yes" if personal else "no")])
        L.append("")
    for concept, props in spec["applies"].items():
        L.append("applies to %s:" % concept)
        w = max(len(p.rstrip("!")) for p in props)
        for p in props:
            req = p.endswith("!")
            L.append("  " + (p.rstrip("!").ljust(w) + "   required" if req else p))
        L.append("")
    for h in spec.get("helpers", []):
        head, rule = h
        L.append("helper " + head)
        L.append("  rule:")
        L += ["    " + r for r in rule.strip("\n").split("\n")]
        L.append("")
    for c in spec["computed"]:
        head, en, id_, d, rule = c
        L.append("computed " + head)
        L += _parts(en, id_, d, ["  personal       no"])
        L.append("  rule:")
        L += ["    " + r for r in rule.strip("\n").split("\n")]
        L.append("")
    return "\n".join(L).rstrip() + "\n"

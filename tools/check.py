"""Mechanical consistency check for system-design/.

Run from anywhere:  python tools/check.py
Exit code 0 when nothing is found, 1 otherwise. Standard library only.

What it checks (see tools/README.md):
  1. Relative links resolve to a file, and anchors to a heading.
  2. Decision IDs (D-xx): one line each in log.md, in order, no gaps;
     every D-xx mentioned anywhere is logged.
  3. Question IDs (Q-xx): no gaps; every question is either closed in
     log.md or listed under an "Open" section of some file — not both.
  4. Candidate findings (CF-xx): no gaps; every CF-xx mentioned exists
     in standard-findings.md.
  5. Rule IDs of the standard (FACT-3, CALC-45..47, ...) exist in
     ../uniti-standard/rules.md.
  6. The status in a spec file's header matches its row in README.md.

It cannot find text that contradicts a later decision: that needs reading.
"""

import os
import re
import sys

ROOT = os.path.dirname(os.path.dirname(os.path.abspath(__file__)))
RULES = os.path.join(ROOT, "..", "uniti-standard", "rules.md")
STATUSES = ("Done", "In discussion", "Not started")

problems = []


def report(kind, where, msg):
    problems.append((kind, where, msg))


def read(path):
    with open(path, encoding="utf-8") as f:
        return f.read()


def md_files():
    out = []
    for dirpath, dirnames, filenames in os.walk(ROOT):
        dirnames[:] = [d for d in dirnames if not d.startswith(".")]
        for name in filenames:
            if name.endswith(".md"):
                out.append(os.path.join(dirpath, name))
    return sorted(out)


def rel(path):
    return os.path.relpath(path, ROOT).replace(os.sep, "/")


def strip_code(text):
    """Remove fenced code blocks and inline code, keeping line count."""
    text = re.sub(r"```.*?```", lambda m: "\n" * m.group(0).count("\n"), text, flags=re.S)
    return re.sub(r"`[^`\n]*`", "", text)


_anchor_cache = {}


def anchors(path):
    if path not in _anchor_cache:
        found = set()
        for heading in re.findall(r"^#{1,6} (.+?)\s*$", strip_code(read(path)), re.M):
            slug = re.sub(r"[^\w\- ]", "", heading.strip().lower()).replace(" ", "-")
            found.add(slug)
        _anchor_cache[path] = found
    return _anchor_cache[path]


def line_of(text, index):
    return text.count("\n", 0, index) + 1


# 1. Links -----------------------------------------------------------------

def check_links(files):
    for path in files:
        text = read(path)
        for m in re.finditer(r"\]\(([^)\s]+)\)", text):
            link = m.group(1)
            if re.match(r"[a-z]+:", link):
                continue
            target, _, anchor = link.partition("#")
            target_path = os.path.normpath(os.path.join(os.path.dirname(path), target)) if target else path
            where = f"{rel(path)}:{line_of(text, m.start())}"
            if not os.path.exists(target_path):
                report("link", where, f"missing file: {link}")
            elif anchor and target_path.endswith(".md") and anchor not in anchors(target_path):
                report("link", where, f"missing anchor: {link}")
        # Relative paths written as code, such as `../../archived/06-SPEK-KERNEL.md`
        for m in re.finditer(r"`((?:\.\./)+[^`\s]*)`", text):
            target_path = os.path.normpath(os.path.join(os.path.dirname(path), m.group(1)))
            if not os.path.exists(target_path):
                report("link", f"{rel(path)}:{line_of(text, m.start())}", f"missing path in code: {m.group(1)}")


# 2–4. IDs -----------------------------------------------------------------

def mentions(files, prefix):
    """{number: first place it is mentioned} for IDs such as D-12."""
    seen = {}
    for path in files:
        text = strip_code(read(path))
        for m in re.finditer(rf"\b{prefix}-(\d+)\b", text):
            seen.setdefault(int(m.group(1)), f"{rel(path)}:{line_of(text, m.start())}")
    return seen


def check_gaps(prefix, numbers, where):
    if numbers:
        missing = sorted(set(range(1, max(numbers) + 1)) - set(numbers))
        if missing:
            report("ids", where, f"{prefix}-xx numbers never used: {missing}")


def check_decisions(files):
    log = read(os.path.join(ROOT, "log.md"))
    logged = [int(n) for n in re.findall(r"^\| D-(\d+) \|", log, re.M)]
    if logged != sorted(logged):
        report("ids", "log.md", "decision lines are not in order")
    dupes = sorted({n for n in logged if logged.count(n) > 1})
    if dupes:
        report("ids", "log.md", f"decisions logged twice: {dupes}")
    check_gaps("D", logged, "log.md")
    for n, where in sorted(mentions(files, "D").items()):
        if n not in logged:
            report("ids", where, f"D-{n:02d} is mentioned but not in log.md")


def open_sections(path):
    """Text of every section whose heading is 'Open' (to the next heading of the same level)."""
    text = strip_code(read(path))
    out = []
    for m in re.finditer(r"^(#{2,4}) Open\s*$", text, re.M):
        level = len(m.group(1))
        end = re.compile(rf"^#{{1,{level}}} ", re.M).search(text, m.end())
        out.append(text[m.end(): end.start() if end else len(text)])
    return out


def check_questions(files):
    log = read(os.path.join(ROOT, "log.md"))
    closed = {int(n) for n in re.findall(r"^\| Q-(\d+) \|", log, re.M)}
    open_ = {}
    for path in files:
        if os.path.basename(path) == "README.md" and os.path.dirname(path) == ROOT:
            continue  # the README only repeats them
        for section in open_sections(path):
            # An open item is a table row "| Q-xx |" or a heading "### Q-xx"; other mentions
            # (a plan saying "Q-29 answered") are not items.
            for n in re.findall(r"^(?:\| |#{3,5} )Q-(\d+)\b", section, re.M):
                open_.setdefault(int(n), set()).add(rel(path))
    all_q = mentions(files, "Q")
    check_gaps("Q", list(all_q), "all files")
    for n, where in sorted(all_q.items()):
        if n not in closed and n not in open_:
            report("ids", where, f"Q-{n:02d} is neither closed in log.md nor under an Open section")
        if n in closed and n in open_:
            report("ids", ", ".join(sorted(open_[n])), f"Q-{n:02d} is closed in log.md but still under Open")


def check_findings(files):
    findings = read(os.path.join(ROOT, "standard-findings.md"))
    defined = [int(n) for n in re.findall(r"^\| CF-(\d+) \|", findings, re.M)]
    check_gaps("CF", defined, "standard-findings.md")
    for n, where in sorted(mentions(files, "CF").items()):
        if n not in defined:
            report("ids", where, f"CF-{n:02d} is mentioned but not in standard-findings.md")


# 5. Rule IDs of the standard ----------------------------------------------

def check_rules(files):
    if not os.path.exists(RULES):
        report("rules", rel(RULES), "rules.md of the standard not found; rule IDs not checked")
        return
    rules = set(re.findall(r"^\| ([A-Z]+-\d+) \|", read(RULES), re.M))
    prefixes = sorted({r.split("-")[0] for r in rules})
    pattern = re.compile(rf"\b({'|'.join(prefixes)})-(\d+)(?:\s*\.\.\s*(\d+))?\b")
    for path in files:
        text = strip_code(read(path))
        for m in pattern.finditer(text):
            prefix, first, last = m.group(1), m.group(2), m.group(3)
            for number in filter(None, (first, last)):
                rule = f"{prefix}-{number}"
                if rule not in rules:
                    report("rules", f"{rel(path)}:{line_of(text, m.start())}", f"{rule} is not in the standard's rules.md")


# 6. Statuses --------------------------------------------------------------

def first_status(text):
    for status in STATUSES:
        if text.strip().startswith(status):
            return status
    return None


def check_statuses():
    readme = read(os.path.join(ROOT, "README.md"))
    for row in re.findall(r"^\|.*\|\s*$", readme, re.M):
        cells = [c.strip() for c in row.strip("|").split("|")]
        if len(cells) < 4:
            continue
        link = re.search(r"\]\((spec/[^)#]+\.md)\)", cells[2])
        if not link:
            continue
        readme_status = first_status(cells[3])
        header = re.search(r"\*\*Status:\s*([^*.(]+)", read(os.path.join(ROOT, link.group(1))))
        file_status = first_status(header.group(1)) if header else None
        if readme_status and file_status and readme_status != file_status:
            report("status", link.group(1), f'header says "{file_status}", README.md says "{readme_status}"')


def main():
    files = md_files()
    check_links(files)
    check_decisions(files)
    check_questions(files)
    check_findings(files)
    check_rules(files)
    check_statuses()
    for kind, where, msg in problems:
        print(f"[{kind}] {where}: {msg}")
    print(f"{len(problems)} problem(s) in {len(files)} files.")
    return 1 if problems else 0


if __name__ == "__main__":
    sys.exit(main())

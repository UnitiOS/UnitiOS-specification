"""The stored form: each domain's module as a module-text document, kinds of action added; checked by the draft's tool."""
import json
import os
import sys

HERE = os.path.dirname(os.path.abspath(__file__))
TOOL = r'C:\Users\fareza\Desktop\Uniti\system-design\test\Q-15-module-format\tool'
sys.path.insert(0, TOOL)
sys.path.insert(0, HERE)
import document as D  # noqa: E402
import from_notation as FN  # noqa: E402
from calculator.module_set import ModuleSet  # noqa: E402
from kinds import KINDS  # noqa: E402


def build(dom):
    text = open(os.path.join(HERE, dom + '.uniti'), encoding='utf-8').read()
    modules = FN.read(text, markdown=False)
    ms = ModuleSet(modules)
    doc = FN.document(modules[0], ms)
    doc['content'].update(KINDS[dom])
    doc['forms']['action_kind'] = '1'
    problems = D.check(doc)
    return doc, problems


if __name__ == '__main__':
    for dom in sys.argv[1:]:
        doc, problems = build(dom)
        print(dom, len(doc['content']), 'cards;', len(problems), 'problems')
        for p in problems[:20]:
            print('  ', p)
        open(os.path.join(HERE, dom + '.json'), 'w', encoding='utf-8').write(D.pretty(doc))

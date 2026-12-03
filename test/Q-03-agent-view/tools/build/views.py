"""Make the two forms of the model given to agents, and the formula-language sheet.

Form A, "map and cards": one map page, one card file per concept.
Form B, "stored": the module-text document as the system stores it.
"""
import json
import os
import re
import shutil
import sys

HERE = os.path.dirname(os.path.abspath(__file__))
STD = r'C:\Users\fareza\Desktop\Uniti\uniti-standard'
OUT = r'C:\Users\fareza\Desktop\Uniti\agent-test'

ORG = {'trading': 'Nusantara Outdoor — a distributor of camping and outdoor gear (Jakarta and Surabaya)',
       'clinic': 'Klinik Sehat Sentosa — an outpatient clinic with a laboratory and a pharmacy',
       'insurance': 'PT Asuransi Sejahtera — a general insurer selling health and motor insurance'}


def section(path, start, stop):
    text = open(path, encoding='utf-8').read()
    i = text.index(start)
    j = text.index(stop, i + len(start))
    return text[i:j].rstrip() + '\n'


def formula_sheet():
    f06 = os.path.join(STD, 'form', '06-calculation-rules.md')
    an = os.path.join(STD, 'appendix', 'A-notation.md')
    parts = [
        '# The formula language\n\nExcerpts of the Uniti Standard, unchanged: the operations, how expressions are written, time, numbers, and empty and not computable.\n',
        section(f06, '### 2.5 Operation list', '### 2.6 Intermediate values'),
        section(an, '### 2.3 Fixed values', '### 2.5 Names and addresses'),
        section(an, '### 2.6 Expressions', '### 2.8 Modules, cards, and rules'),
        section(f06, '### 2.7 Time in calculation', '### 2.10 Direction in calculation'),
    ]
    return '\n'.join(parts)


def splitcards(text):
    """Split notation into (heading, block) pairs."""
    blocks, cur = [], []
    for line in text.split('\n'):
        if line and not line.startswith(' ') and cur:
            blocks.append('\n'.join(cur).rstrip())
            cur = []
        cur.append(line)
    if cur:
        blocks.append('\n'.join(cur).rstrip())
    return [b for b in blocks if b.strip()]


def kind_text(name, k):
    L = ['kind_of_action %s' % name, '  label.en       ' + k['label']['en'], '  label.id       ' + k['label']['id'],
         '  definition.en  ' + k['definition']['en']]
    for e, d in k['entities'].items():
        extra = ', repeats within %s' % d['within'] if d.get('repeats') else ''
        L.append('  entity         %s: %s, %s%s' % (e, d['concept'], d['is'], extra))
    for p, d in k['given'].items():
        L.append('  part           %s → %s.%s%s' % (p, d['entity'], d['property'], ', required' if d.get('required') else ''))
    for e, props in k.get('fixed', {}).items():
        for p, v in props.items():
            val = v['value']
            shown = val.get('choice') or val.get('entity') or ('%s %s' % (val.get('number'), ''.join(val.get('unit', {}).keys())))
            L.append('  fixed          %s.%s = %s' % (e, p, shown))
    return '\n'.join(L)


def map_and_cards(dom, dest):
    sys.path.insert(0, HERE)
    import importlib
    spec = importlib.import_module(dom).spec
    from kinds import KINDS
    text = open(os.path.join(HERE, dom + '.uniti'), encoding='utf-8').read()
    blocks = splitcards(text)
    head = {}
    for b in blocks:
        first = b.split('\n')[0]
        head[first] = b
    props = {p[0]: p for p in spec['properties']}
    lists = {c[0]: c for c in spec.get('choice_lists', [])}
    os.makedirs(os.path.join(dest, 'cards'), exist_ok=True)
    M = ['# Map of the model', '', '**Organisation:** ' + ORG[dom] + '.', '',
         'Module `%s`. One line per concept: its labels (English / Indonesian), what it is, its properties, its computed properties, and the kinds of action that create or change it. '
         'Open `cards/<Concept>.md` for every card of a concept in full: definitions, value types, rules.' % spec['module'], '',
         '| Concept | What it is | Properties | Computed | Kinds of action |', '|---|---|---|---|---|']
    for cname, en, id_, d in spec['concepts']:
        applied = [p.rstrip('!') for p in spec['applies'].get(cname, [])]
        comps = [c for c in spec['computed'] if c[0].startswith(cname + '.')]
        cnames = [c[0].split('.')[1].split(' ')[0] for c in comps]
        ks = [n for n, k in KINDS[dom].items() if any(e['concept'] == cname for e in k['entities'].values())]
        M.append('| **%s** (%s / %s) | %s | %s | %s | %s |' % (
            cname, en, id_, d,
            ', '.join('%s (%s)' % (p, props[p][2]) for p in applied),
            ', '.join('%s (%s)' % (n, c[1]) for n, c in zip(cnames, comps)) or '—',
            ', '.join(ks) or '—'))
        # the card file
        C = ['# %s — every card' % cname, '', '```uniti', head['concept ' + cname], '']
        used_lists = set()
        for p in applied:
            typ = props[p][1]
            C.append(head['property %s : %s' % (p, typ)])
            C.append('')
            if typ.startswith('choice '):
                used_lists.add(typ.split()[1])
        app = [b for b in blocks if b.startswith('applies to %s:' % cname)]
        C += app + ['']
        for c in comps:
            C.append(head['computed ' + c[0]])
            C.append('')
        for l in sorted(used_lists):
            C.append(head['choice_list %s, closed' % l])
            C.append('')
        for n in ks:
            C.append(kind_text(n, KINDS[dom][n]))
            C.append('')
        C.append('```')
        open(os.path.join(dest, 'cards', cname + '.md'), 'w', encoding='utf-8').write('\n'.join(C) + '\n')
    M += ['', '**Choice lists:** ' + '; '.join('%s (%s) — %s' % (n, en, ', '.join(ch)) for n, ch, en, _, _ in spec.get('choice_lists', [])) + '.', '',
          '**Kinds of action** — the only ways an agent writes: ' + '; '.join('`%s` (%s)' % (n, k['label']['en']) for n, k in KINDS[dom].items()) + '.']
    open(os.path.join(dest, 'map.md'), 'w', encoding='utf-8').write('\n'.join(M) + '\n')


def stored(dom, dest):
    os.makedirs(dest, exist_ok=True)
    shutil.copy(os.path.join(HERE, dom + '.json'), os.path.join(dest, 'module.json'))
    open(os.path.join(dest, 'about.md'), 'w', encoding='utf-8').write(
        '# About the model\n\n**Organisation:** %s.\n\n`module.json` is the organisation\'s module, as the system stores it: every card — concepts, properties, '
        'computed properties with their rules as formula trees, choice lists, and kinds of action (`form: action_kind`), the only ways an agent writes.\n' % ORG[dom])


if __name__ == '__main__':
    sheet = formula_sheet()
    for form in ('map-and-cards', 'stored'):
        for dom in ('trading', 'clinic', 'insurance'):
            dest = os.path.join(OUT, '%s-%s' % (dom, form), 'model')
            if os.path.exists(dest):
                shutil.rmtree(dest)
            if form == 'map-and-cards':
                map_and_cards(dom, dest)
            else:
                stored(dom, dest)
            open(os.path.join(dest, 'formula-language.md'), 'w', encoding='utf-8').write(sheet)
    print('ok')

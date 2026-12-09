"""Check one unit of the build-ready edition (D-333, D-336, D-339) against the last commit.

    python tools/clean_check.py <file or folder> [...]

A unit is a file or a component folder. Compares the IDs it holds now with those in
HEAD: decision, question, candidate-finding, invariant, and standard rule IDs; and the
decision markers "*(D-xx" that state a decision. Reports what was dropped, so that a
person can check that each was history only. Standard library only.
"""
import io, os, re, subprocess, sys

PAT = re.compile(r'\b(D-\d+|Q-\d+|CF-\d+|I-[A-Z]\d+|[A-Z]{3,}-\d+)\b')
MARK = re.compile(r'\*\((D-\d+)')

def files(unit):
    if os.path.isdir(unit):
        return sorted(os.path.join(unit, f).replace('\\', '/') for f in os.listdir(unit) if f.endswith('.md'))
    return [unit]

def head(path):
    r = subprocess.run(['git', 'show', 'HEAD:' + path], capture_output=True, text=True, encoding='utf-8')
    return r.stdout if r.returncode == 0 else ''

def main(units):
    for unit in units:
        paths = files(unit)
        old_paths = paths
        if os.path.isdir(unit):
            r = subprocess.run(['git', 'ls-tree', '--name-only', 'HEAD', unit.rstrip('/') + '/'],
                               capture_output=True, text=True, encoding='utf-8')
            old_paths = [p for p in r.stdout.split() if p.endswith('.md')]
        old = ''.join(head(p) for p in old_paths)
        new = ''.join(io.open(p, encoding='utf-8').read() for p in paths)
        o, n = set(PAT.findall(old)), set(PAT.findall(new))
        om, nm = set(MARK.findall(old)), set(MARK.findall(new))
        print(f'{unit}: words {len(old.split())} -> {len(new.split())}')
        print('  dropped IDs:', ', '.join(sorted(o - n)) or 'none')
        print('  dropped decision markers:', ', '.join(sorted(om - nm)) or 'none')
        print('  "In short":', 'yes' if '*In short:*' in new else 'MISSING')
        print('  "Build sheet":', 'yes' if '### Build sheet' in new else 'none')
        rest = len(re.findall(r'[Cc]hanged by D-|~~|[Ww]idened by D-|[Ss]ince D-\d+\*|[Bb]efore D-\d+', new))
        print('  marks of history left:', rest)

if __name__ == '__main__':
    main(sys.argv[1:])

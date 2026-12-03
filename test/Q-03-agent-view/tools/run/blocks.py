"""Split an answer file into per-question blocks; print the formula and T of the formula questions."""
import os, re, sys
S = os.path.dirname(os.path.abspath(__file__))

def blocks(name):
    text = open(os.path.join(S, 'out', name + '.md'), encoding='utf-8').read()
    parts = re.split(r'^#{1,3}\s*([TCI]\d+)\b.*$', text, flags=re.M)
    return {parts[i]: parts[i + 1] for i in range(1, len(parts) - 1, 2)}

if __name__ == '__main__':
    for name in sys.argv[2:]:
        b = blocks(name)
        for q in sys.argv[1].split(','):
            print('=====', name, q)
            print(b.get(q, '(missing)').strip())

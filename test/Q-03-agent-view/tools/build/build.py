import sys, importlib
sys.path.insert(0, '.')
from gen import notation
name = sys.argv[1]
spec = importlib.import_module(name).spec
text = notation(spec)
open(name + '.uniti', 'w', encoding='utf-8').write(text)
print(len(text.splitlines()), 'lines')

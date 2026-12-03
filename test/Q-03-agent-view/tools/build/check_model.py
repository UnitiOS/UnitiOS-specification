import importlib
import os
import subprocess
import sys

HERE = os.path.dirname(os.path.abspath(__file__))
sys.path.insert(0, HERE)
from data import example  # noqa: E402

REF = r'C:\Users\fareza\Desktop\Uniti\uniti-standard\reference'

dom = sys.argv[1]
d = importlib.import_module(dom + '_data')
mod = importlib.import_module(dom).spec['module']
text = example('check', mod.split('@')[0] + '-check@v1', [mod], d.E, '1 Dec 2026 09:00 WIB', d.ASKS)
check = os.path.join(HERE, dom + '_check.uniti')
open(check, 'w', encoding='utf-8').write(text)
r = subprocess.run([sys.executable, '-m', 'calculator.examples', os.path.join(HERE, dom + '.uniti'), check,
                    os.path.join(REF, '..', 'content', 'code-lists.md')],
                   cwd=REF, capture_output=True, text=True, encoding='utf-8')
print(r.stdout[-4000:], r.stderr[-3000:])

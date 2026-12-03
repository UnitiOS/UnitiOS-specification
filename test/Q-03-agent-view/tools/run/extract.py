"""From each run's stream: the final answer, the files actually read, denials, cost."""
import glob, json, os, sys
S = os.path.dirname(os.path.abspath(__file__))
rows = []
for path in sorted(glob.glob(os.path.join(S, 'out', '*.jsonl'))):
    name = os.path.basename(path)[:-6]
    reads, other, result, cost, turns, denials = [], [], None, None, None, []
    for line in open(path, encoding='utf-8'):
        try:
            ev = json.loads(line)
        except Exception:
            continue
        if ev.get('type') == 'assistant':
            for c in ev['message'].get('content', []):
                if c.get('type') == 'tool_use':
                    inp = c['input']
                    if c['name'] == 'Read':
                        reads.append(inp.get('file_path', '').replace(chr(92), '/').split('agent-test/')[-1])
                    else:
                        other.append('%s %s' % (c['name'], json.dumps(inp, ensure_ascii=False)[:120]))
        if ev.get('type') == 'result':
            result, cost, turns, denials = ev.get('result'), ev.get('total_cost_usd'), ev.get('num_turns'), ev.get('permission_denials', [])
    open(os.path.join(S, 'out', name + '.md'), 'w', encoding='utf-8').write(result or '(no result)')
    rows.append((name, len(set(reads)), len(other), len(denials), turns, cost))
    if '-v' in sys.argv:
        print(name, '\n  reads:', sorted(set(reads)), '\n  other:', other[:8], '\n  denied:', denials)
for r in rows:
    print('%-32s reads=%-3s other=%-3s denied=%-2s turns=%-4s cost=%s' % r)

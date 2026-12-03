"""Write sample data as an example section of the reference notation."""

def facts_block(entities, recorded):
    rows = []
    for eid, (concept, valid, props) in entities.items():
        rows.append((eid, 'type', concept, valid))
        for p, v in props.items():
            rows.append((eid, p, v, valid))
    w1 = max(len(r[0]) for r in rows); w2 = max(len(r[1]) for r in rows); w3 = max(len(r[2]) for r in rows)
    out = ['  facts        recorded ' + recorded]
    for e, p, v, valid in rows:
        out.append('    %s  %s  %s  valid %s' % (e.ljust(w1), p.ljust(w2), v.ljust(w3), valid))
    return out

def example(name, module, uses, entities, recorded, asks, zone='WIB'):
    """asks: list of (example_name, question, T, R, result)."""
    L = ['module ' + module] + ['  uses ' + u for u in uses] + ['']
    first = None
    for i, (ex, q, T, R, res) in enumerate(asks):
        L += ['example ' + ex, '  kind         compute', '  title        ' + ex.replace('_', ' '),
              '  explanation  Sample data check.', '  zone         ' + zone]
        if first is None:
            L += facts_block(entities, recorded); first = ex
        else:
            L += ['  facts        as in ' + first]
        L += ['  ask          %s   T: %s   R: %s' % (q, T, R), '  result       ' + res, '']
    return '\n'.join(L)

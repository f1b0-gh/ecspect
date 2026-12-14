"""Match executed tests to Cargo listings and inherited results."""

def check_listed_population(listing, actual, baseline=''):
    from collections import Counter
    import re
    from delivery_qualification import check_population
    from workspace_debug_resume import identities

    converted = re.sub(r'(?m)^(.+): test$', r'test \1 ... ok', listing)
    listed = identities(converted)
    counts = re.findall(r'(?m)^(\d+) tests?, (\d+) benchmarks?$', listing)
    if (not listed or not counts or any(n != 1 for n in listed.values())
            or any(int(bench) for _, bench in counts)
            or sum(int(n) for n, _ in counts) != sum(listed.values())):
        raise ValueError('missing, duplicate or inconsistent Cargo listing')
    got = identities(actual)
    expected_pairs = Counter((suite, name) for suite, name, _ in listed)
    actual_pairs = Counter()
    for (suite, name, status), count in got.items():
        actual_pairs[(suite, name)] += count
    if actual_pairs != expected_pairs:
        raise ValueError('executed tests differ from Cargo listing')
    inherited = Counter()
    for text in ([baseline] if isinstance(baseline, str) else baseline):
        inherited |= identities(text)
    if inherited - got:
        raise ValueError('inherited test missing or status changed')
    return check_population(actual, actual, set())

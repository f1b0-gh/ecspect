"""Exact predecessor contract; never mutate a running producer receipt."""
TERMINAL = 'native_read_owner_unified_cargo_profiles_and_fifty_one_cases_passed_pending_review'
WAITING = 'waiting_for_original_native_readback_cargo'
LABELS = ('owner-api-red', 'format', 'check-default', 'check-analytics',
          'check-antalya', 'check-tls', 'native-tests-debug',
          'native-tests-release', 'clippy-workspace')


def predecessor_view(receipt):
    status = receipt.get('status')
    if status not in (WAITING, 'running', TERMINAL):
        raise ValueError('original owner stopped without qualified completion')
    rows = receipt.get('results')
    if not isinstance(rows, list) or len(rows) > len(LABELS):
        raise ValueError('unexpected command population')
    for i, row in enumerate(rows):
        expected = 101 if i == 0 else 0
        if (row.get('label') != LABELS[i]
                or type(row.get('exit_code')) is not int or row['exit_code'] != expected
                or type(row.get('expected_exit')) is not int or row['expected_exit'] != expected):
            raise ValueError('unexpected predecessor command or exit')
    if status in (WAITING, TERMINAL):
        if receipt.get('active') is not None or receipt.get('active_pid') is not None:
            raise ValueError('idle/terminal predecessor still has active work')
        if len(rows) != (0 if status == WAITING else len(LABELS)):
            raise ValueError('incomplete predecessor command population')
    return dict(receipt, status='running' if status == WAITING else status,
                commands=[dict(exit_code=0) for _ in rows])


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

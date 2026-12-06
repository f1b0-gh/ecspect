"""Reconcile an interrupted libtest population without counting unfinished work.

Callers authenticate the source inventories, commands, exit codes and logs.
This helper only establishes exact test identities and safe libtest filters.
"""
from collections import Counter
from pathlib import Path
import re

from qualify_unmapped import require


def identities(text):
    suite = None
    rows = Counter()
    for line in text.splitlines():
        header = re.search(r'Running .+ \(([^)]+)\)', line)
        if header:
            suite = re.sub(r'-[0-9a-f]+$', '', Path(header[1]).name)
        documentation = re.fullmatch(r'\s*Doc-tests (\S+)', line)
        if documentation:
            suite = 'doc-' + documentation[1]
        require(not re.fullmatch(r'test .+? \.\.\. FAILED', line), 'failed test cannot be resumed as a resource interruption')
        match = re.fullmatch(r'test (.+?) \.\.\. (ok|ignored(?:,.*)?)', line)
        if match:
            require(suite is not None, 'test result without suite identity')
            rows[(suite, match[1], match[2])] += 1
    return rows


def skip_completed(full_text, prefix_text):
    full, prefix = identities(full_text), identities(prefix_text)
    require(bool(full) and not prefix - full, 'missing reference or unexpected prefix identity')
    passed = Counter({k: v for k, v in prefix.items() if k[2] == 'ok'})
    expected = Counter({k: v for k, v in full.items() if k[2] == 'ok'})
    skipped = sorted({k[1] for k in passed})
    # libtest --skip uses substring matching, even across other workspace suites.
    # Check all still-unqualified passes and every ignored declaration.
    retained = (expected - passed) + Counter({k: v for k, v in full.items() if k[2] != 'ok'})
    require(all(not any(name in k[1] for name in skipped) for k in retained),
            'skip filter would hide an unqualified or ignored test')
    return skipped


def reconcile(full_text, prefix_text, resumed_text):
    skip_completed(full_text, prefix_text)
    full, prefix, resumed = identities(full_text), identities(prefix_text), identities(resumed_text)
    passed = Counter({k: v for k, v in prefix.items() if k[2] == 'ok'})
    require(resumed == full - passed, 'resumed population missing, repeated or altered')
    return passed + resumed

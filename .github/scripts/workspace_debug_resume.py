"""Read named libtest and rustdoc outcomes for exact workspace qualification."""
from collections import Counter
from pathlib import Path
import re


def require(condition, message):
    if not condition:
        raise ValueError(message)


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

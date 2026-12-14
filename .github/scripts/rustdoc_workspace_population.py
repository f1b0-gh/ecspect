"""Reconcile Cargo's listing with rustdoc's compile-only and compile-fail result annotations."""
import re
from exports_workspace_gate import check_listed_population as check_exact_population
from workspace_debug_resume import identities


def check_listed_population(listing, actual, baseline=''):
    # Rustdoc omits this result-only annotation from --list. Keep the execution
    # and inherited statuses verbatim; adapt only names in their own doc suite.
    # All counts, multiplicities, failures and inherited identities are still
    # checked by the existing exact-population gate.
    executed = {(suite, name) for suite, name, _ in identities(actual)}
    suite = None
    lines = []
    for line in listing.splitlines(keepends=True):
        if re.search(r'Running .+ \([^)]+\)', line):
            suite = None
        header = re.fullmatch(r'\s*Doc-tests (\S+)\s*', line)
        if header:
            suite = 'doc-' + header[1]
        test = re.fullmatch(r'(.+ - (?:.+ )?\(line [0-9]+\)): test(\n?)', line)
        if suite is not None and test:
            for suffix in (' - compile', ' - compile fail'):
                annotated = test[1] + suffix
                if (suite, annotated) in executed:
                    line = annotated + ': test' + test[2]
                    break
        lines.append(line)
    return check_exact_population(''.join(lines), actual, baseline)

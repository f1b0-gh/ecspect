"""Qualification boundaries for the reconciled delivery candidate."""
from collections import Counter
import re

from workspace_debug_resume import identities


def predecessor_view(receipt):
    commands = []
    for row in receipt["results"]:
        actual, expected = row.get("exit_code"), row.get("expected_exit", 0)
        valid = type(actual) is int and type(expected) is int and expected in (0, 1) and actual == expected
        commands.append(dict(exit_code=0 if valid else 1))
    status = receipt["status"]
    if status == "waiting_for_original_detect_check":
        status = "running"
    return dict(receipt, status=status, commands=commands)


def check_population(text, baseline, selected):
    inherited = identities(baseline)
    expected = inherited + Counter((suite, name, "ok") for suite, name in selected)
    actual = identities(text)
    if not inherited or actual != expected:
        raise ValueError("lost, duplicated, changed or unexpectedly excluded test identity")
    summaries = [tuple(map(int, row)) for row in re.findall(
        r"test result: ok\. (\d+) passed; (\d+) failed; (\d+) ignored;", text)]
    passed = sum(n for key, n in actual.items() if key[2] == "ok")
    ignored = sum(n for key, n in actual.items() if key[2] != "ok")
    totals = tuple(sum(row[i] for row in summaries) for i in range(3))
    if not summaries or totals != (passed, 0, ignored):
        raise ValueError("test summaries disagree with the exact population")
    return dict(passed=passed, ignored=ignored, suites=len(summaries))

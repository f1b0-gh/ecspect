"""A failed RED command is expected only in the exact predecessor campaign."""
import copy
import unittest
from exports_workspace_gate import predecessor_view, check_listed_population
from finish_correspondence_chain import observe

TERMINAL = 'native_read_owner_unified_cargo_profiles_and_fifty_one_cases_passed_pending_review'
LABELS = ['owner-api-red', 'format', 'check-default', 'check-analytics',
          'check-antalya', 'check-tls', 'native-tests-debug',
          'native-tests-release', 'clippy-workspace']


def complete():
    return dict(status=TERMINAL, driver_pid=12, active=None, active_pid=None,
        results=[dict(label=label, exit_code=101 if i == 0 else 0,
                      expected_exit=101 if i == 0 else 0) for i, label in enumerate(LABELS)])


class OwnerGate(unittest.TestCase):
    def test_exact_red_and_eight_successes_release_the_queue(self):
        raw = complete(); original = copy.deepcopy(raw)
        view = predecessor_view(raw)
        self.assertTrue(observe(view, TERMINAL, 12, None, None, command_exits=True))
        self.assertEqual(raw, original)

    def test_wait_requires_same_live_handle(self):
        raw = dict(status='waiting_for_original_native_readback_cargo', driver_pid=12,
                   results=[], active=None, active_pid=None)
        view = predecessor_view(raw)
        self.assertFalse(observe(view, TERMINAL, 12, '123', '123', command_exits=True))
        with self.assertRaises(ValueError):
            observe(view, TERMINAL, 12, '123', None, command_exits=True)

    def test_missing_duplicate_or_unexpected_command_never_passes(self):
        variants = []
        for action in ['missing', 'duplicate', 'renamed', 'reordered']:
            raw = complete()
            if action == 'missing': raw['results'].pop()
            if action == 'duplicate': raw['results'].append(raw['results'][-1])
            if action == 'renamed': raw['results'][-1]['label'] = 'not-clippy'
            if action == 'reordered': raw['results'].reverse()
            variants.append(raw)
        for raw in variants:
            with self.subTest(raw=raw):
                with self.assertRaises(ValueError): predecessor_view(raw)

    def test_exit_contract_is_not_delegated_to_the_receipt(self):
        for index, actual, expected in [(0, 0, 0), (0, 1, 1), (1, 101, 101),
                                        (1, True, True), (1, None, 0)]:
            raw = complete(); raw['results'][index].update(exit_code=actual, expected_exit=expected)
            with self.subTest(index=index, actual=actual):
                with self.assertRaises(ValueError): predecessor_view(raw)

    def test_active_terminal_and_unknown_status_are_refused(self):
        for patch in [dict(active='test'), dict(active_pid=99), dict(status='failed')]:
            with self.subTest(patch=patch):
                with self.assertRaises(ValueError): predecessor_view(complete() | patch)


LIST = """Running unittests src/lib.rs (/tmp/deps/core-a12)
new: test
retained: test
live: test
3 tests, 0 benchmarks
"""
BASE = """Running unittests src/lib.rs (/tmp/deps/core-b12)
test retained ... ok
test live ... ignored, requires service
test result: ok. 1 passed; 0 failed; 1 ignored;
"""
RUN = BASE.replace('test result:', 'test new ... ok\ntest result:').replace('1 passed;', '2 passed;')


class PopulationGate(unittest.TestCase):
    def test_full_list_with_inherited_statuses_passes(self):
        self.assertEqual(check_listed_population(LIST, RUN, BASE),
                         dict(passed=2, ignored=1, suites=1))

    def test_omission_duplication_extra_or_false_summary_refused(self):
        for run in [BASE, RUN + RUN, RUN.replace('new ... ok', 'extra ... ok'),
                    RUN.replace('2 passed', '3 passed')]:
            with self.subTest(run=run):
                with self.assertRaises(ValueError): check_listed_population(LIST, run, BASE)

    def test_lost_baseline_and_new_ignore_refused(self):
        for listing, run in [(LIST.replace('retained: test\n', ''),
                              RUN.replace('test retained ... ok\n', '').replace('2 passed', '1 passed')),
                             (LIST, RUN.replace('retained ... ok', 'retained ... ignored').replace(
                                 '2 passed', '1 passed').replace('1 ignored', '2 ignored'))]:
            with self.subTest(run=run):
                with self.assertRaises(ValueError): check_listed_population(listing, run, BASE)

    def test_overlapping_baselines_do_not_demand_duplicate_execution(self):
        self.assertEqual(check_listed_population(LIST, RUN, [BASE, BASE]),
                         dict(passed=2, ignored=1, suites=1))

    def test_empty_and_duplicate_lists_refused(self):
        for listing in ['', LIST + LIST, LIST.replace('3 tests', '4 tests')]:
            with self.subTest(listing=listing):
                with self.assertRaises(ValueError): check_listed_population(listing, RUN)


if __name__ == '__main__': unittest.main()

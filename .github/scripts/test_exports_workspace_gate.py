"""Check the exact population and statuses of executed Cargo tests."""
import unittest
from exports_workspace_gate import check_listed_population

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

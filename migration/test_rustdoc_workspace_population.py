"""A rustdoc result annotation must not hide missing or changed tests."""
import unittest
from rustdoc_workspace_population import check_listed_population

LIST = '''   Doc-tests ecspect_core
crates/ecspect-core/src/lib.rs - (line 8): test
1 test, 0 benchmarks
'''
RUN = '''   Doc-tests ecspect_core
test crates/ecspect-core/src/lib.rs - (line 8) - compile fail ... ok
test result: ok. 1 passed; 0 failed; 0 ignored;
'''


class RustdocPopulation(unittest.TestCase):
    def test_compile_fail_listing_matches_execution_without_losing_baseline(self):
        self.assertEqual(check_listed_population(LIST, RUN, RUN),
                         dict(passed=1, ignored=0, suites=1))

    def test_compile_only_listing_keeps_rustdocs_runtime_annotation(self):
        listed = LIST.replace(' - (line 8)', ' - conversion::ConversionPlan::load_many (line 379)')
        baseline = RUN.replace(' - (line 8)', ' - conversion::ConversionPlan::load_many (line 379)')
        actual = baseline.replace("compile fail", "compile")
        self.assertEqual(check_listed_population(listed, actual, actual), dict(passed=1, ignored=0, suites=1))
        with self.assertRaises(ValueError):
            check_listed_population(listed, actual, baseline)

    def test_ordinary_doctest_keeps_its_identity(self):
        run = RUN.replace(' - compile fail', '')
        self.assertEqual(check_listed_population(LIST, run, run),
                         dict(passed=1, ignored=0, suites=1))

    def test_missing_renamed_duplicated_or_failed_doctest_refused(self):
        for run in ['', RUN.replace('line 8', 'line 9'), RUN + RUN,
                    RUN.replace('... ok', '... FAILED'),
                    RUN.replace('... ok', '... ignored').replace('1 passed', '0 passed').replace('0 ignored', '1 ignored')]:
            with self.subTest(run=run), self.assertRaises(ValueError):
                check_listed_population(LIST, run, RUN)

    def test_compile_fail_annotation_cannot_be_removed_from_inherited_test(self):
        with self.assertRaises(ValueError):
            check_listed_population(LIST, RUN.replace(' - compile fail', ''), RUN)

    def test_annotation_is_not_folded_for_ordinary_test_targets(self):
        header = 'Running unittests src/lib.rs (/tmp/deps/ecspect_core-a12)'
        with self.assertRaises(ValueError):
            check_listed_population(LIST.replace('   Doc-tests ecspect_core', header),
                                    RUN.replace('   Doc-tests ecspect_core', header))

    def test_same_line_in_another_crate_is_not_the_same_test(self):
        with self.assertRaises(ValueError):
            check_listed_population(LIST, RUN.replace('Doc-tests ecspect_core', 'Doc-tests other'))

    def test_unknown_annotation_and_incorrect_totals_refused(self):
        for run in [RUN.replace('compile fail', 'unknown annotation'), RUN.replace('1 passed', '2 passed')]:
            with self.subTest(run=run), self.assertRaises(ValueError):
                check_listed_population(LIST, run)


if __name__ == '__main__':
    unittest.main()

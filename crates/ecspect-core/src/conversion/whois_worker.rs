//! Test-only process boundaries for the retained WHOIS class matrix.
use std::ops::Range;

pub(super) fn batch_range(index: usize, total: usize) -> Option<Range<usize>> {
    (index < total.div_ceil(4)).then(|| index * 4..(index * 4 + 4).min(total))
}

pub(super) fn completed(success: bool, stdout: &[u8], stderr: &[u8], index: usize) -> bool {
    let (Ok(stdout), Ok(stderr)) = (std::str::from_utf8(stdout), std::str::from_utf8(stderr))
    else {
        return false;
    };
    let summaries: Vec<_> = stdout
        .lines()
        .filter(|line| line.starts_with("test result:"))
        .collect();
    let markers: Vec<_> = stderr
        .lines()
        .filter(|line| line.starts_with("WHOIS worker complete "))
        .collect();
    success
        && summaries.len() == 1
        && summaries[0].starts_with("test result: ok. 1 passed; 0 failed; 0 ignored;")
        && markers == [format!("WHOIS worker complete {index}")]
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn partitions_cover_every_group_once_and_reject_invalid_indices() {
        let groups: Vec<_> = (0..23)
            .filter_map(|i| batch_range(i, 90))
            .flatten()
            .collect();
        assert_eq!(groups, (0..90).collect::<Vec<_>>());
        assert_eq!(batch_range(22, 90), Some(88..90));
        assert!(batch_range(23, 90).is_none());
        assert!(batch_range(usize::MAX, 90).is_none());
        assert!(batch_range(0, 0).is_none());
    }

    #[test]
    fn worker_requires_one_successful_test_and_its_own_completion_marker() {
        let ok = b"test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 99 filtered out; finished in 0.01s\n";
        let marker = b"WHOIS worker complete 3\n";
        assert!(completed(true, ok, marker, 3));
        assert!(!completed(false, ok, marker, 3));
        assert!(!completed(true, ok, marker, 2));
        assert!(!completed(true, ok, b"", 3));
        assert!(!completed(
            true,
            ok,
            b"WHOIS worker complete 3\nWHOIS worker complete 3\n",
            3
        ));
        assert!(!completed(
            true,
            b"test result: ok. 0 passed; 0 failed; 0 ignored;",
            marker,
            3
        ));
        assert!(!completed(
            true,
            b"test result: ok. 1 passed; 0 failed; 1 ignored;",
            marker,
            3
        ));
        assert!(!completed(
            true,
            &[ok.as_slice(), ok.as_slice()].concat(),
            marker,
            3
        ));
    }
}

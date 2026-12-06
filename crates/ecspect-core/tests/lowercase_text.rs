//! Exercise the runtime helper with independently specified normalization results.
#[path = "../src/conversion/lowercase_text.rs"]
mod lowercase_text;

#[test]
fn network_names_are_lowercased_without_trimming_or_protocol_inference() {
    for (source, expected) in [
        ("YouTube", "youtube"),
        ("HTTPS", "https"),
        ("  WebEx \t", "  webex \t"),
        ("", ""),
        ("youtube", "youtube"),
        ("A\"B\\C\n", "a\"b\\c\n"),
    ] {
        assert_eq!(
            lowercase_text::normalize(source, 64).as_deref(),
            Some(expected)
        );
    }
}

#[test]
fn unicode_lowercase_preserves_distinctions_from_case_folding() {
    for (source, expected) in [
        ("CAFÉ", "café"),
        ("İ", "i\u{307}"),
        ("ΟΣ", "ος"),
        ("ΟΣΑ", "οσα"),
        ("ẞ", "ß"),
        ("Straße", "straße"),
        ("KELVIN", "kelvin"),
        ("中文🙂", "中文🙂"),
    ] {
        assert_eq!(
            lowercase_text::normalize(source, 64).as_deref(),
            Some(expected)
        );
    }
}

#[test]
fn expansion_is_bounded_in_output_utf8_bytes() {
    assert_eq!(lowercase_text::normalize("İ", 2), None);
    assert_eq!(
        lowercase_text::normalize("İ", 3).as_deref(),
        Some("i\u{307}")
    );
    assert_eq!(lowercase_text::normalize("İİ", 5), None);
    assert_eq!(
        lowercase_text::normalize("İİ", 6).as_deref(),
        Some("i\u{307}i\u{307}")
    );
    assert_eq!(lowercase_text::normalize("ΟΣ", 3), None);
    assert_eq!(lowercase_text::normalize("ΟΣ", 4).as_deref(), Some("ος"));
    assert_eq!(lowercase_text::normalize("A", 0), None);
    assert_eq!(lowercase_text::normalize("", 0).as_deref(), Some(""));
    assert_eq!(lowercase_text::normalize("K", 1).as_deref(), Some("k"));
    assert_eq!(
        lowercase_text::normalize("ABC", usize::MAX).as_deref(),
        Some("abc")
    );
}

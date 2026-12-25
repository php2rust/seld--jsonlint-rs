//! Port of tests/Utf8ValidatorTest.php. Names and assertions are
//! PHPUnit's; `assertContains()` on a string is a substring check, and a
//! loop of upstream's is one case per octet.
//!
//! Upstream: seld/jsonlint tests/Utf8ValidatorTest.php

use php2rs_compatibility_tools::value::{Key, Value};
use php2rs_seld_jsonlint::ParsingException;
use php2rs_seld_jsonlint::utf8_validator::validate;
use rstest::rstest;

fn invalid(input: &[u8]) -> ParsingException {
    validate(input).unwrap_err()
}

fn assert_contains(needle: &str, e: &ParsingException) {
    let message = String::from_utf8_lossy(e.message()).into_owned();
    assert!(message.contains(needle), "{message:?}");
}

/// `'"abcd'.$bytes.'"'`.
fn quoted(bytes: &[u8]) -> Vec<u8> {
    let mut s = b"\"abcd".to_vec();
    s.extend_from_slice(bytes);
    s.push(b'"');
    s
}

#[rstest]
#[case::empty(b"")]
#[case::two_octets("abcdé".as_bytes())]
#[case::three_octets("euro sign: € and more".as_bytes())]
#[case::four_octets("musical clef: 𝄞".as_bytes())]
#[case::newlines(b"line 1\nline 2\nline 3")]
fn testValidUtf8(#[case] input: &[u8]) {
    assert!(validate(input).is_ok());
}

#[rstest]
fn testNotAContinuationOctet(
    #[values(
        None,
        Some(246),
        Some(247),
        Some(248),
        Some(249),
        Some(250),
        Some(251),
        Some(252),
        Some(253),
        Some(254)
    )]
    octet: Option<u8>,
) {
    let input = octet.map_or_else(|| quoted(&[233]), |o| quoted(&[195, o]));
    let e = invalid(&input);
    assert_contains("Non-UTF8 character found", &e);
    assert_contains(" which is not a continuation octet.", &e);
}

#[test]
fn testPrematureEndOfString() {
    let e = invalid(b"\"abcd\xe9");
    assert_contains("Non-UTF8 character found", &e);
    assert_contains(
        ", end of string was found instead of a continuation octet.",
        &e,
    );
}

#[rstest]
fn testForbiddenOctets(
    #[values(192, 193, 245, 255)] forbidden: u8,
    #[values(true, false)] after_e9: bool,
) {
    let input = if after_e9 {
        quoted(&[233, forbidden])
    } else {
        quoted(&[forbidden])
    };
    let e = invalid(&input);
    assert_contains("Non-UTF8 character found", &e);
    assert_contains(
        " which is one of the four forbidden values (C0, C1, F5, FF).",
        &e,
    );
}

#[test]
fn testUnwantedContinuationOctet() {
    let e = invalid(&quoted(&[129]));
    assert_contains("Non-UTF8 character found", &e);
    assert_contains(" which is a continuation octet.", &e);
}

#[rstest]
fn testForbiddenSurrogatePairs(#[values(true, false)] third: bool) {
    for i in 160..=191_u8 {
        let input = if third {
            quoted(&[237, i, 129])
        } else {
            quoted(&[237, i])
        };
        let e = invalid(&input);
        assert_contains("Non-UTF8 character found", &e);
        assert_contains(" which is into the forbidden range of surrogate pairs.", &e);
    }
}

#[rstest]
fn testOtherInvalidOctetSequences(#[values(true, false)] continued: bool) {
    for i in 246..255_u8 {
        let input = if continued {
            quoted(&[i, 129, 129, 129])
        } else {
            quoted(&[i])
        };
        let e = invalid(&input);
        assert_contains("Non-UTF8 character found", &e);
        assert_contains(" which is invalid.", &e);
    }
}

#[test]
fn testExceptionExposesPositionDetails() {
    // 255 (0xFF) is one of the always-forbidden octets, so the failure
    // is reported on the octet itself rather than a following one.
    let e = invalid(b"ab\xff");
    let details = e.details();
    assert!(Value::Int(255).identical(details.get(&Key::from("current_octet")).unwrap()));
    assert!(Value::Int(1).identical(details.get(&Key::from("line")).unwrap()));
    assert!(Value::from("255").identical(e.key().unwrap()));
}

//! Port of tests/JsonParserTest.php. Names and assertions are PHPUnit's:
//! `assertContains()` on a string is a substring check, `assertEquals()`
//! is PHPUnit's loose comparison ([`phpunit_equals`]) and `json_decode()`
//! is php-value's. The fixture files are in `tests/data/fixtures`;
//! `nonvalidutf8.json` (an ISO 8859-15 `é`) is written in the test, as
//! the repository holds no binary files.
//!
//! testDetectsKeyOverridesWithEmpty and testDuplicateKeysWithEmpty run
//! only before PHP 7.1 (`n/a`).
//!
//! Upstream: seld/jsonlint tests/JsonParserTest.php

use std::fs;
use std::time::Instant;

use php2rs_compatibility_tools::value::json::{decode_assoc, decode_object};
use php2rs_compatibility_tools::value::serialize::serialize;
use php2rs_compatibility_tools::value::vectors::phpunit_equals;
use php2rs_compatibility_tools::value::{Key, PhpArray, Value, php_array};
use php2rs_seld_jsonlint::json_parser::{
    ALLOW_COMMENTS, ALLOW_DUPLICATE_KEYS, ALLOW_DUPLICATE_KEYS_TO_ARRAY, DETECT_KEY_CONFLICTS,
    PARSE_TO_ASSOC, VALIDATE_UTF8_ENCODING,
};
use php2rs_seld_jsonlint::{Error, JsonParser, Kind, ParsingException};
use rstest::rstest;

/// `JsonParserTest::$json`.
const JSON: [&str; 40] = [
    "42",
    "42.3",
    "0.3",
    "-42",
    "-42.3",
    "-0.3",
    "2e1",
    "2E1",
    "-2e1",
    "-2E1",
    "2E+2",
    "2E-2",
    "-2E+2",
    "-2E-2",
    "true",
    "false",
    "null",
    "\"\"",
    "[]",
    "{}",
    "\"string\"",
    "[\"a\", \"sdfsd\"]",
    "{\"foo\":\"bar\", \"bar\":\"baz\", \"\":\"buz\"}",
    "{\"\":\"foo\", \"_empty_\":\"bar\"}",
    r#""\u00c9v\u00e9nement""#,
    r#""http:\/\/foo.com""#,
    r#""zo\\mg""#,
    r#"{"test":"\u00c9v\u00e9nement"}"#,
    r#"["\u00c9v\u00e9nement"]"#,
    "\"foo/bar\"",
    r#"{"test":"http:\/\/foo\\zomg"}"#,
    r#"["http:\/\/foo\\zomg"]"#,
    "{\"\":\"foo\"}",
    "{\"a\":\"b\", \"b\":\"c\"}",
    "0",
    "\"\"",
    r#""\u0022""#,
    r#""Argument \u0022input\u0022 has an invalid value: ...""#,
    "\"👻\"",
    r#""\u1f47d""#,
];

fn json_decode(input: &str) -> Value {
    decode_object(input.as_bytes(), 512, false).unwrap()
}

fn parse(input: &str, flags: i64) -> Value {
    JsonParser::new().parse(input.as_bytes(), flags).unwrap()
}

/// `assertSame()` on values without objects.
fn assert_same(expected: &Value, actual: &Value, message: &str) {
    assert_eq!(serialize(expected), serialize(actual), "{message}");
}

/// The `ParsingException` (or subclass) that `parse()` throws.
fn parsing_exception(input: &[u8], flags: i64) -> ParsingException {
    match JsonParser::new().parse(input, flags) {
        Ok(value) => panic!("parsed {value:?}"),
        Err(Error::Parsing(e)) => e,
        Err(e) => panic!("{e}"),
    }
}

fn message(e: &ParsingException) -> String {
    String::from_utf8_lossy(e.message()).into_owned()
}

fn assert_contains(needle: &str, e: &ParsingException) {
    assert!(message(e).contains(needle), "{:?}", message(e));
}

fn fixture(name: &str) -> Vec<u8> {
    fs::read(format!(
        "{}/tests/data/fixtures/{name}",
        env!("CARGO_MANIFEST_DIR")
    ))
    .unwrap()
}

/// `$object->$name`.
fn property(object: &Value, name: &str) -> Option<Value> {
    object.as_object().and_then(|o| {
        o.properties()
            .get(&Key::from_bytes(name.as_bytes()))
            .cloned()
    })
}

#[rstest]
#[case::int("42")]
#[case::float("42.3")]
#[case::fraction("0.3")]
#[case::negative("-42")]
#[case::negative_float("-42.3")]
#[case::negative_fraction("-0.3")]
#[case::exponent("2e1")]
#[case::exponent_upper("2E1")]
#[case::negative_exponent("-2e1")]
#[case::negative_exponent_upper("-2E1")]
#[case::exponent_plus("2E+2")]
#[case::exponent_minus("2E-2")]
#[case::negative_exponent_plus("-2E+2")]
#[case::negative_exponent_minus("-2E-2")]
#[case::true_("true")]
#[case::false_("false")]
#[case::null("null")]
#[case::empty_string("\"\"")]
#[case::empty_array("[]")]
#[case::empty_object("{}")]
#[case::string("\"string\"")]
#[case::array("[\"a\", \"sdfsd\"]")]
#[case::object("{\"foo\":\"bar\", \"bar\":\"baz\", \"\":\"buz\"}")]
#[case::empty_key("{\"\":\"foo\", \"_empty_\":\"bar\"}")]
#[case::unicode(r#""\u00c9v\u00e9nement""#)]
#[case::escaped_slash(r#""http:\/\/foo.com""#)]
#[case::escaped_backslash(r#""zo\\mg""#)]
#[case::unicode_member(r#"{"test":"\u00c9v\u00e9nement"}"#)]
#[case::unicode_element(r#"["\u00c9v\u00e9nement"]"#)]
#[case::slash("\"foo/bar\"")]
#[case::escapes_member(r#"{"test":"http:\/\/foo\\zomg"}"#)]
#[case::escapes_element(r#"["http:\/\/foo\\zomg"]"#)]
#[case::only_empty_key("{\"\":\"foo\"}")]
#[case::two_members("{\"a\":\"b\", \"b\":\"c\"}")]
#[case::zero("0")]
#[case::empty_string_again("\"\"")]
#[case::escaped_quote(r#""\u0022""#)]
#[case::escaped_quotes(r#""Argument \u0022input\u0022 has an invalid value: ...""#)]
#[case::emoji("\"👻\"")]
#[case::five_hex_digits(r#""\u1f47d""#)]
fn testParsesValidStrings(#[case] input: &str) {
    assert!(phpunit_equals(&json_decode(input), &parse(input, 0)));
}

#[rstest]
#[case::nul(r#""\u0000""#)]
#[case::controls(r#""\u0001\u001f""#)]
#[case::one_and_two_bytes(r#""\u007f\u0080\u009f""#)]
#[case::two_and_three_bytes(r#""\u00e9\u07ff\u0800\uffff""#)]
#[case::surrogate_pair(r#""\ud83d\ude00""#)]
#[case::surrogate_pair_in_text(r#""a\ud834\udd1eb""#)]
#[case::first_and_last_pair(r#""\ud800\udc00\udbff\udfff""#)]
#[case::escaped_backslashes(r#""\\ud83d\\ude00""#)]
#[case::escaped_backslash_and_pair(r#""\\\ud83d\ude00""#)]
fn testParsesUnicodeEscapes(#[case] input: &str) {
    assert_same(&json_decode(input), &parse(input, 0), input);
}

#[rstest]
#[case::first(r#"{"\u0000a": 1}"#, 0)]
#[case::only_nul(r#"{"\u0000": 1}"#, 0)]
#[case::second(r#"{"a": 1, "\u0000b": 2}"#, 0)]
#[case::second_detect(r#"{"a": 1, "\u0000b": 2}"#, DETECT_KEY_CONFLICTS)]
#[case::second_allow(r#"{"a": 1, "\u0000b": 2}"#, ALLOW_DUPLICATE_KEYS)]
fn testErrorOnNulPrefixedKeyInObjectMode(#[case] input: &str, #[case] flags: i64) {
    let e = parsing_exception(input.as_bytes(), flags);
    assert_contains("The decoded property name is invalid", &e);
}

#[test]
fn testNulInKeysMatchesJsonDecode() {
    let json = r#"{"\u0000a": 1, "b\u0000": 2}"#;
    let expected = decode_assoc(json.as_bytes(), 512, false).unwrap();
    assert_same(&expected, &parse(json, PARSE_TO_ASSOC), json);

    let json = r#"{"a\u0000b": 1}"#;
    assert!(phpunit_equals(&json_decode(json), &parse(json, 0)));
}

#[test]
fn testErrorOnTrailingComma() {
    let e = parsing_exception(b"{\n    \"foo\":\"bar\",\n}", 0);
    assert_contains("It appears you have an extra trailing comma", &e);
}

#[rstest]
#[case::form_feed(b"\x0c{}")]
#[case::vertical_tab(b"{}\x0b")]
#[case::form_feed_in_array(b"[1,\x0c2]")]
fn testErrorOnNonJsonWhitespace(#[case] input: &[u8]) {
    let e = parsing_exception(input, 0);
    assert_contains("Parse error on line 1", &e);
}

#[test]
fn testErrorOnInvalidQuotes() {
    let e = parsing_exception(b"{\n    \"foo\": 'bar',\n}", 0);
    assert_contains(
        "Invalid string, it appears you used single quotes instead of double quotes",
        &e,
    );
}

#[test]
fn testErrorOnUnescapedBackslash() {
    let e = parsing_exception(b"{\n    \"foo\": \"bar\\z\",\n}", 0);
    assert_contains(
        "Invalid string, it appears you have an unescaped backslash at: \\z",
        &e,
    );
}

#[test]
fn testErrorOnLongUnescapedBackslash() {
    let e = parsing_exception(
        b"{\n    \"#3026386-26 - Drush fatal error after upgrading to 8.6.6, 8.5.9, or 7.62: PHP Fatal error: Uncaught TYPO3\\PharStreamWrapper\\Exception\": \"https://www.drupal.org/files/issues/2019-01-16/d8-3026386-26.patch\"\n}",
        0,
    );
    let expected = "Parse error on line 1:\n{    \"#3026386-26 - Drush\n----^\nInvalid string, it appears you have an unescaped backslash at: \\Phar";
    assert_eq!(expected, message(&e));
}

#[test]
fn testErrorOnLongUnescapedBackslash2() {
    let e = parsing_exception(
        b"{\n    \"#3026386-26 - Drush fatal error after upgrading to 8.6.6, 8.5.9, or 7.62: PHP Fatal error\": \"https://www.drupal.org/files/issues/201\\9-01-16/d8-3026386-26.patch\n}",
        0,
    );
    let expected = "Parse error on line 2:\n...: PHP Fatal error\": \"https://www.drupal.\n----------------------^\nInvalid string, it appears you have an unescaped backslash at: \\9-01";
    assert_eq!(expected, message(&e));
}

#[test]
fn testErrorOnUnterminatedString() {
    let e = parsing_exception(b"{\"bar\": \"foo}", 0);
    assert_contains(
        "Invalid string, it appears you forgot to terminate a string, or attempted to write a multiline string which is invalid",
        &e,
    );
}

#[test]
fn testErrorOnMultilineString() {
    let e = parsing_exception(b"{\"bar\": \"foo\nbar\"}", 0);
    assert_contains(
        "Invalid string, it appears you forgot to terminate a string, or attempted to write a multiline string which is invalid",
        &e,
    );
}

#[test]
fn testErrorAtBeginning() {
    let e = parsing_exception(b"\n\n", 0);
    assert_contains("Parse error on line 1:\n\n^", &e);
}

#[test]
fn testAvoidLeakingInfoForInvalidFiles() {
    let e = parsing_exception(b"ABCD", 0);
    assert_contains("Parse error on line 1:\nA...\n^", &e);
}

#[test]
fn testParsesMultiInARow() {
    let mut parser = JsonParser::new();
    for input in JSON {
        let value = parser.parse(input.as_bytes(), 0).unwrap();
        assert!(phpunit_equals(&json_decode(input), &value), "{input}");
    }
}

/// Drops `value` without recursion: a value nested thousands of levels
/// deep would overflow a test thread's stack in php-value's recursive
/// drop, which PHP's own garbage collection does not do.
fn discard(value: Value) {
    let mut stack = vec![value];
    while let Some(value) = stack.pop() {
        match &value {
            Value::Array(array) => stack.extend(array.values().cloned()),
            Value::Object(object) => stack.extend(object.properties().values().cloned()),
            _ => {}
        }
    }
}

/// `provideScalableInputs()`.
fn scalable_input(name: &str, n: usize) -> String {
    match name {
        "nested objects" => format!("{}1{}", "{\"a\":".repeat(n), "}".repeat(n)),
        "nested arrays" => format!("{}1{}", "[".repeat(n), "]".repeat(n)),
        "flat array" => format!("[{}]", vec!["1"; n].join(",")),
        "flat array of strings" => format!("[{}]", vec!["\"s\""; n].join(", ")),
        _ => format!(
            "{{{}}}",
            (1..=n)
                .map(|i| format!("\"k{i}\": 1"))
                .collect::<Vec<_>>()
                .join(", ")
        ),
    }
}

#[rstest]
#[case::nested_objects("nested objects", 5000)]
#[case::nested_arrays("nested arrays", 5000)]
#[case::flat_array("flat array", 10000)]
#[case::flat_array_of_strings("flat array of strings", 10000)]
#[case::flat_object("flat object", 10000)]
fn testParsingTimeScalesLinearly(#[case] generator: &str, #[case] size: usize) {
    let mut parser = JsonParser::new();

    let input = scalable_input(generator, size);
    let start = Instant::now();
    discard(parser.parse(input.as_bytes(), 0).unwrap());
    discard(parser.parse(input.as_bytes(), PARSE_TO_ASSOC).unwrap());
    let small = start.elapsed().as_secs_f64();

    let input = scalable_input(generator, size * 4);
    let start = Instant::now();
    discard(parser.parse(input.as_bytes(), 0).unwrap());
    discard(parser.parse(input.as_bytes(), PARSE_TO_ASSOC).unwrap());
    let large = start.elapsed().as_secs_f64();

    // 4x the input should take ~4x the time, quadratic parsing takes ~16x
    assert!(large / small < 8.0, "{large} / {small}");
}

#[test]
fn testParsesDeeplyNestedInputs() {
    let mut parser = JsonParser::new();
    let depth = 20000;

    let mut objects = parser
        .parse(
            format!("{}1{}", "{\"a\":".repeat(depth), "}".repeat(depth)).as_bytes(),
            0,
        )
        .unwrap();
    let mut arrays = parser
        .parse(
            format!("{}1{}", "[".repeat(depth), "]".repeat(depth)).as_bytes(),
            0,
        )
        .unwrap();

    // json_decode/json_encode can't handle this much nesting, so walk it instead
    for _ in 0..depth {
        objects = property(&objects, "a").unwrap();
        arrays = arrays
            .as_array()
            .unwrap()
            .get(&Key::Int(0))
            .unwrap()
            .clone();
    }
    assert!(Value::Int(1).identical(&objects));
    assert!(Value::Int(1).identical(&arrays));
}

#[test]
fn testDetectsKeyOverrides() {
    let e = parsing_exception(b"{\"a\":\"b\", \"a\":\"c\"}", DETECT_KEY_CONFLICTS);
    assert_eq!(Kind::DuplicateKey, e.kind());
    assert_contains("Duplicate key: a", &e);
    assert!(Value::from("a").identical(e.key().unwrap()));
    assert!(
        Value::Array(php_array!["line" => 1_i64, "key" => "a"])
            .identical(&Value::Array(e.details().clone()))
    );
}

#[test]
fn testDuplicateKeys() {
    let input = "{\"a\":\"b\", \"a\":\"c\", \"a\":\"d\"}";

    let result = parse(input, ALLOW_DUPLICATE_KEYS);
    assert!(
        ["a", "a.1", "a.2"]
            .iter()
            .all(|name| property(&result, name).is_some())
    );

    let result = parse(input, ALLOW_DUPLICATE_KEYS | PARSE_TO_ASSOC);
    assert!(Value::Array(php_array!["a" => "b", "a.1" => "c", "a.2" => "d"]).identical(&result));
}

#[test]
fn testDuplicateKeysToArray() {
    let input = "{\"a\":\"b\", \"a\":\"c\", \"a\":\"d\"}";

    let result = parse(input, ALLOW_DUPLICATE_KEYS_TO_ARRAY);
    let a = property(&result, "a").unwrap();
    let duplicates = property(&a, "__duplicates__").unwrap();
    assert!(Value::Array(PhpArray::list(["b", "c", "d"].map(Value::from))).identical(&duplicates));

    let result = parse(input, ALLOW_DUPLICATE_KEYS_TO_ARRAY | PARSE_TO_ASSOC);
    assert!(
        Value::Array(php_array![
            "a" => php_array!["__duplicates__" => PhpArray::list(["b", "c", "d"].map(Value::from))]
        ])
        .identical(&result)
    );
}

#[test]
fn testParsesIntegersOutsideOfTheIntRangeAsFloats() {
    let (max, min) = (i64::MAX.to_string(), i64::MIN.to_string());
    for json in ["0", "-0", "1", "-1", &max, &min] {
        assert_same(&json_decode(json), &parse(json, 0), json);
    }

    let long = format!("1{}", "0".repeat(30));
    for json in [
        "9223372036854775808",
        "-9223372036854775809",
        "12345678901234567890",
        &long,
        "2147483648",
        "-2147483649",
    ] {
        assert_same(&json_decode(json), &parse(json, 0), json);
    }

    let json = r#"{"id": 18446744073709551615, "ids": [9223372036854775807, 9223372036854775808]}"#;
    assert!(phpunit_equals(&json_decode(json), &parse(json, 0)));
}

#[test]
fn testParseToArray() {
    let json = "{\"one\":\"a\", \"two\":{\"three\": \"four\"}, \"\": \"empty\"}";
    let result = parse(json, PARSE_TO_ASSOC);
    assert!(
        decode_assoc(json.as_bytes(), 512, false)
            .unwrap()
            .identical(&result)
    );
}

#[test]
fn testFileValidUTF8() {
    let string = JsonParser::new()
        .parse(&fixture("validutf8.json"), VALIDATE_UTF8_ENCODING)
        .unwrap();
    assert!(phpunit_equals(&string, &Value::from("abcdé")));
}

#[test]
fn testFileNonValidUTF8() {
    // nonvalidutf8.json: "abcd" and ISO 8859-15 é.
    let e = parsing_exception(b"\"abcd\xe9\"\n", VALIDATE_UTF8_ENCODING);
    assert_eq!(Kind::InvalidEncoding, e.kind());
    assert_contains("Non-UTF8 character found", &e);
}

#[test]
fn testFileWithBOM() {
    let e = parsing_exception(&fixture("bom.json"), 0);
    assert_contains("BOM detected", &e);
}

#[test]
fn testLongString() {
    let json = format!("{{\"k\":\"{}\"}}", "a\\n".repeat(10000));
    assert!(phpunit_equals(&json_decode(&json), &parse(&json, 0)));
}

#[test]
fn testParseNoneTerminatingString() {
    match JsonParser::new().parse(b"{\"", 0) {
        Ok(value) => assert!(phpunit_equals(&Value::from(""), &value)),
        Err(Error::Parsing(e)) => assert_contains(
            "Invalid string, it appears you forgot to terminate a string",
            &e,
        ),
        Err(e) => panic!("{e}"),
    }
}

/// `provideStringsWithComments()`.
fn with_comments(case: &str) -> (Vec<u8>, Vec<u8>) {
    if case == "fixture" {
        (
            fixture("with-comments.json"),
            fixture("without-comments.json"),
        )
    } else {
        let (with, valid) = case.split_once(" => ").unwrap();
        (with.as_bytes().to_vec(), valid.as_bytes().to_vec())
    }
}

#[rstest]
#[case::line_comment(r#"["a", "sdfsd"]//test => ["a", "sdfsd"]"#)]
#[case::block_comment(r#"[/*"a",*/ "sdfsd"]// => ["sdfsd"]"#)]
#[case::comment_in_string(r#"["a", "sdf//sd"]/**/ => ["a", "sdf//sd"]"#)]
#[case::leading_comment(r#"/**/{/*"":*/"g":"foo"} => {"g":"foo"}"#)]
#[case::trailing_comment(r#"{"a":"b"}//, "b":"c"} => {"a":"b"}"#)]
#[case::fixture("fixture")]
fn testParsesJsonStringWithComments(#[case] case: &str) {
    let (with_comment, valid) = with_comments(case);
    let mut parser = JsonParser::new();
    assert!(parser.lint(&with_comment, 0).unwrap().is_some());
    assert!(
        parser
            .lint(&with_comment, ALLOW_COMMENTS)
            .unwrap()
            .is_none()
    );

    let expected = decode_object(&valid, 512, false).unwrap();
    assert!(phpunit_equals(
        &expected,
        &parser.parse(&with_comment, ALLOW_COMMENTS).unwrap()
    ));
}

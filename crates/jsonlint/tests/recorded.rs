//! The recorded answers of upstream's `JsonParser::parse()` and
//! `Utf8Validator::validate()` (`tests/data/json_parser.json`, from
//! `oracle/recorders/json_parser.php`): values compared as `serialize()`
//! gives them, exceptions by class, message and details.
//!
//! Upstream: none

use std::sync::LazyLock;

use php2rs_compatibility_tools::value::serialize::serialize;
use php2rs_compatibility_tools::value::{PhpArray, Value, error_handler};
use php2rs_seld_jsonlint::{Error, JsonParser, utf8_validator};
use serde_json::Value as Json;

static DATA: LazyLock<Json> =
    LazyLock::new(|| serde_json::from_str(include_str!("data/json_parser.json")).unwrap());

fn hex(text: &Json) -> Vec<u8> {
    let text = text.as_str().unwrap();
    (0..text.len())
        .step_by(2)
        .map(|i| u8::from_str_radix(&text[i..i + 2], 16).unwrap())
        .collect()
}

fn show(bytes: &[u8]) -> String {
    String::from_utf8_lossy(bytes).into_owned()
}

/// What PHP gave for one parse, in the recording's terms.
fn answer(input: &[u8], flags: i64) -> (Json, Vec<(i64, String)>) {
    let (result, errors) = error_handler::collect(|| JsonParser::new().parse(input, flags));
    let errors = errors
        .iter()
        .map(|e| (e.level.constant(), show(e.message.as_bytes())))
        .collect();
    let mut row = serde_json::Map::new();
    match result {
        Ok(value) => {
            row.insert("value".into(), to_hex(serialize(&value).as_bytes()));
        }
        Err(e) => {
            row.insert("class".into(), Json::from(e.class()));
            row.insert("message".into(), to_hex(&e.message()));
            if let Error::Parsing(e) = e {
                let details = Value::Array(e.details().clone());
                row.insert("details".into(), to_hex(serialize(&details).as_bytes()));
            }
        }
    }
    (Json::Object(row), errors)
}

fn to_hex(bytes: &[u8]) -> Json {
    const DIGITS: &[u8; 16] = b"0123456789abcdef";
    let text: String = bytes
        .iter()
        .flat_map(|b| [DIGITS[usize::from(b >> 4)], DIGITS[usize::from(b & 15)]])
        .map(char::from)
        .collect();
    Json::from(text)
}

#[test]
fn parse_matches_php() {
    let mut failures = Vec::new();
    let cases = DATA["parse"].as_array().unwrap();
    for case in cases {
        let input = hex(&case["input"]);
        let flags = case["flags"].as_i64().unwrap();
        let (actual, errors) = answer(&input, flags);
        let mut expected = case.as_object().unwrap().clone();
        expected.remove("input");
        expected.remove("flags");
        let expected_errors: Vec<(i64, String)> =
            expected.remove("errors").map_or_else(Vec::new, |e| {
                e.as_array()
                    .unwrap()
                    .iter()
                    .map(|p| (p[0].as_i64().unwrap(), p[1].as_str().unwrap().to_owned()))
                    .collect()
            });
        if Json::Object(expected.clone()) != actual || expected_errors != errors {
            let explain = |row: &Json| {
                ["value", "class", "message", "details"]
                    .iter()
                    .filter_map(|k| {
                        row.get(*k).map(|v| {
                            format!(
                                "{k}={}",
                                match *k {
                                    "class" => v.to_string(),
                                    _ => show(&hex(v)),
                                }
                            )
                        })
                    })
                    .collect::<Vec<_>>()
                    .join(" | ")
            };
            failures.push(format!(
                "input {:?} flags {flags}\n  php:  {} {expected_errors:?}\n  rust: {} {errors:?}",
                show(&input),
                explain(&Json::Object(expected)),
                explain(&actual),
            ));
        }
    }
    assert!(
        failures.is_empty(),
        "{} of {} differ:\n{}",
        failures.len(),
        cases.len(),
        failures
            .iter()
            .take(20)
            .cloned()
            .collect::<Vec<_>>()
            .join("\n")
    );
}

#[test]
fn unicode_escapes_match_php() {
    let exceptions: Vec<(u32, Vec<u8>)> = DATA["unicode"]
        .as_array()
        .unwrap()
        .iter()
        .map(|p| (u32::try_from(p[0].as_u64().unwrap()).unwrap(), hex(&p[1])))
        .collect();
    assert_eq!(65_536, DATA["unicode_count"].as_u64().unwrap());
    let mut parser = JsonParser::new();
    let mut differ = Vec::new();
    for cp in 0..=0xffff_u32 {
        let value = parser
            .parse(format!("\"\\u{cp:04X}\"").as_bytes(), 0)
            .unwrap();
        let Value::String(actual) = value else {
            panic!("{cp:04X}: {value:?}");
        };
        let expected = exceptions.iter().find(|(c, _)| *c == cp).map_or_else(
            || char::from_u32(cp).unwrap().to_string().into_bytes(),
            |(_, v)| v.clone(),
        );
        if actual.as_bytes() != expected {
            differ.push(format!(
                "{cp:04X}: {:?} != {:?}",
                show(&actual),
                show(&expected)
            ));
        }
    }
    assert!(differ.is_empty(), "{}", differ.join("\n"));
}

#[test]
fn utf8_validation_matches_php() {
    let mut failures = Vec::new();
    for case in DATA["utf8"].as_array().unwrap() {
        let input = hex(&case["input"]);
        let actual = utf8_validator::validate(&input);
        let ok = match (&actual, case.get("class")) {
            (Ok(()), None) => true,
            (Err(e), Some(class)) => {
                let details: PhpArray = case["details"]
                    .as_object()
                    .unwrap()
                    .iter()
                    .map(|(k, v)| {
                        let value = match v {
                            Json::Null => Value::Null,
                            Json::String(s) => Value::from(s.as_str()),
                            other => Value::Int(other.as_i64().unwrap()),
                        };
                        (k.as_str(), value)
                    })
                    .fold(PhpArray::new(), |mut array, (k, v)| {
                        array.insert(k, v);
                        array
                    });
                e.kind().class() == class.as_str().unwrap()
                    && e.message() == hex(&case["message"])
                    && serialize(&Value::Array(e.details().clone()))
                        == serialize(&Value::Array(details))
            }
            _ => false,
        };
        if !ok {
            failures.push(format!("{:?}: {actual:?} vs {case}", show(&input)));
        }
    }
    assert!(failures.is_empty(), "{}", failures.join("\n"));
}

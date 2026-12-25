//! `Utf8Validator::validate()`: checks that a string is well-formed UTF-8
//! (RFC 3629) and reports the first bad octet with its position.
//!
//! The fast path (`mb_check_encoding($input, 'UTF-8')`) is
//! [`str::from_utf8`]: both accept exactly the RFC 3629 encodings.
//!
//! Upstream: seld/jsonlint src/Seld/JsonLint/Utf8Validator.php

use std::str;

use php2rs_compatibility_tools::value::{PhpArray, Value};

use crate::exception::ParsingException;

/// Lowest value a continuation octet (10xxxxxx) may take.
const CONTINUATION_OCTET_MINIMUM: i64 = 128;
/// Highest value a continuation octet (10xxxxxx) may take.
const CONTINUATION_OCTET_MAXIMUM: i64 = 191;

/// The scan state, which becomes the exception's details.
struct Scan {
    current_octet: Option<i64>,
    continuation_octet_needed: i64,
    offset_in_octets_from_string_start: i64,
    offset_in_characters_from_string_start: i64,
    character_start_position_from_string_start: i64,
    line: i64,
    offset_in_octets_from_line_start: i64,
    offset_in_characters_from_line_start: i64,
    character_start_position_from_line_start: i64,
    current_continuation_octet_minimum: i64,
    current_continuation_octet_maximum: i64,
}

impl Scan {
    fn details(&self) -> PhpArray {
        let mut details = PhpArray::new();
        details.insert(
            "current_octet",
            self.current_octet.map_or(Value::Null, Value::Int),
        );
        for (name, value) in [
            ("continuation_octet_needed", self.continuation_octet_needed),
            (
                "offset_in_octets_from_string_start",
                self.offset_in_octets_from_string_start,
            ),
            (
                "offset_in_characters_from_string_start",
                self.offset_in_characters_from_string_start,
            ),
            (
                "character_start_position_from_string_start",
                self.character_start_position_from_string_start,
            ),
            ("line", self.line),
            (
                "offset_in_octets_from_line_start",
                self.offset_in_octets_from_line_start,
            ),
            (
                "offset_in_characters_from_line_start",
                self.offset_in_characters_from_line_start,
            ),
            (
                "character_start_position_from_line_start",
                self.character_start_position_from_line_start,
            ),
            (
                "current_continuation_octet_minimum",
                self.current_continuation_octet_minimum,
            ),
            (
                "current_continuation_octet_maximum",
                self.current_continuation_octet_maximum,
            ),
        ] {
            details.insert(name, Value::Int(value));
        }
        details
    }

    /// `createException($reason, $key, $details, $endOfInput)`.
    fn exception(&self, reason: &str, key: &str, end_of_input: bool) -> ParsingException {
        let middle = if end_of_input {
            format!(
                "; at octet {}, part of the character {}, end of string was found instead of a continuation octet.",
                self.offset_in_octets_from_line_start + 1,
                self.offset_in_characters_from_line_start + 1,
            )
        } else {
            format!(
                "; the octet {}, part of the character {}, has value {}{reason}",
                self.offset_in_octets_from_line_start + 1,
                self.offset_in_characters_from_line_start + 1,
                self.current_octet
                    .map_or_else(String::new, |o| o.to_string()),
            )
        };
        let message = format!(
            "Non-UTF8 character found on line {}{middle} This character starts at octet {} of the current line. (Sequential positions without line splitting: This is at character {} and octet {}. This character starts at octet {}.)",
            self.line,
            self.character_start_position_from_line_start + 1,
            self.offset_in_characters_from_string_start + 1,
            self.offset_in_octets_from_string_start + 1,
            self.character_start_position_from_string_start + 1,
        );
        ParsingException::invalid_encoding(message, key, self.details())
    }
}

/// `Utf8Validator::validate($input)`: `Ok` for valid UTF-8, else the
/// `InvalidEncodingException`.
#[expect(
    clippy::too_many_lines,
    reason = "one scan, in upstream's order of checks"
)]
pub fn validate(input: &[u8]) -> Result<(), ParsingException> {
    if str::from_utf8(input).is_ok() {
        return Ok(());
    }

    let mut scan = Scan {
        current_octet: None,
        continuation_octet_needed: 0,
        offset_in_octets_from_string_start: 0,
        offset_in_characters_from_string_start: -1,
        character_start_position_from_string_start: 0,
        line: 1,
        offset_in_octets_from_line_start: -1,
        offset_in_characters_from_line_start: -1,
        character_start_position_from_line_start: -1,
        current_continuation_octet_minimum: CONTINUATION_OCTET_MINIMUM,
        current_continuation_octet_maximum: CONTINUATION_OCTET_MAXIMUM,
    };
    let mut message_for_continuation_octet_above_maximum: Option<&str> = None;

    for (i, &octet) in (0_i64..).zip(input) {
        let octet = i64::from(octet);
        scan.current_octet = Some(octet);
        scan.offset_in_octets_from_string_start = i;
        scan.offset_in_octets_from_line_start += 1;

        if matches!(octet, 192 | 193 | 245 | 255) {
            return Err(scan.exception(
                " which is one of the four forbidden values (C0, C1, F5, FF).",
                &octet.to_string(),
                false,
            ));
        }

        if scan.continuation_octet_needed > 0 {
            if octet < scan.current_continuation_octet_minimum
                || octet > scan.current_continuation_octet_maximum
            {
                let reason = match message_for_continuation_octet_above_maximum {
                    Some(message) if octet > scan.current_continuation_octet_maximum => message,
                    _ => " which is not a continuation octet.",
                };
                return Err(scan.exception(reason, &octet.to_string(), false));
            }
            scan.continuation_octet_needed -= 1;
            scan.current_continuation_octet_minimum = CONTINUATION_OCTET_MINIMUM;
            scan.current_continuation_octet_maximum = CONTINUATION_OCTET_MAXIMUM;
            message_for_continuation_octet_above_maximum = None;
            continue;
        }

        scan.offset_in_characters_from_string_start += 1;
        scan.offset_in_characters_from_line_start += 1;
        scan.character_start_position_from_string_start = scan.offset_in_octets_from_string_start;
        scan.character_start_position_from_line_start = scan.offset_in_octets_from_line_start;

        if octet < 128 {
            if octet == 10 {
                scan.line += 1;
                scan.offset_in_octets_from_line_start = -1;
                scan.offset_in_characters_from_line_start = -1;
            }
            continue;
        }
        if octet < 192 {
            return Err(scan.exception(
                " which is a continuation octet.",
                &octet.to_string(),
                false,
            ));
        }
        if octet < 224 {
            scan.continuation_octet_needed = 1;
            continue;
        }
        if octet < 240 {
            scan.continuation_octet_needed = 2;
            if octet == 224 {
                scan.current_continuation_octet_minimum = 160;
                scan.current_continuation_octet_maximum = 191;
            }
            if octet == 237 {
                scan.current_continuation_octet_minimum = 128;
                scan.current_continuation_octet_maximum = 159;
                message_for_continuation_octet_above_maximum =
                    Some(" which is into the forbidden range of surrogate pairs.");
            }
            continue;
        }
        if octet < 245 {
            scan.continuation_octet_needed = 3;
            if octet == 240 {
                scan.current_continuation_octet_minimum = 144;
                scan.current_continuation_octet_maximum = 191;
            }
            if octet == 244 {
                scan.current_continuation_octet_minimum = 128;
                scan.current_continuation_octet_maximum = 143;
            }
            continue;
        }
        return Err(scan.exception(" which is invalid.", &octet.to_string(), false));
    }
    if scan.continuation_octet_needed > 0 {
        return Err(scan.exception("", "0", true));
    }
    // The fast path found an error that the scan did not.
    Err(ParsingException::invalid_encoding(
        "Fast-path detected an error that the manual scan could not find. Please report it at https://github.com/Seldaek/jsonlint/issues.",
        "0",
        scan.details(),
    ))
}

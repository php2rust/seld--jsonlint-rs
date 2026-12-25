//! The JSON lexer, ported from zaach/jsonlint through seld/jsonlint.
//!
//! Upstream's rules are PCRE patterns tried in order at the offset (`\G`);
//! here each rule is a small matcher that gives the match PCRE gives in
//! its non-UTF mode: bytes, `.` for any byte but `\n`, and `\b` between a
//! word byte (`[A-Za-z0-9_]`) and another byte.
//!
//! Upstream: seld/jsonlint src/Seld/JsonLint/Lexer.php

use std::iter;

use php2rs_compatibility_tools::value::{PhpArray, Value};

use crate::exception::ParsingException;
use crate::json_parser::ALLOW_COMMENTS;

/// `Lexer::EOF`.
pub const EOF: i64 = 1;
/// `Lexer::T_INVALID`.
pub const T_INVALID: i64 = -1;
/// `Lexer::T_SKIP_WHITESPACE`.
pub const T_SKIP_WHITESPACE: i64 = 0;
/// `Lexer::T_ERROR`.
pub const T_ERROR: i64 = 2;
/// `Lexer::T_BREAK_LINE`.
pub const T_BREAK_LINE: i64 = 3;
/// `Lexer::T_COMMENT`.
pub const T_COMMENT: i64 = 30;
/// `Lexer::T_OPEN_COMMENT`.
pub const T_OPEN_COMMENT: i64 = 31;
/// `Lexer::T_CLOSE_COMMENT`.
pub const T_CLOSE_COMMENT: i64 = 32;

/// The number of rules (`$rules`).
const RULES: usize = 18;

/// `$yylloc`: a token's location.
///
/// The PHP array lists its keys in the order it was built in: `setInput()` gives `first_line, first_column,
/// last_line, last_column`, a match `first_line, last_line,
/// first_column, last_column`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Location {
    /// `first_line`.
    pub first_line: i64,
    /// `first_column`.
    pub first_column: i64,
    /// `last_line`.
    pub last_line: i64,
    /// `last_column`.
    pub last_column: i64,
    /// Whether the keys are in `setInput()`'s order.
    initial: bool,
}

impl Location {
    const fn start() -> Self {
        Self {
            first_line: 1,
            first_column: 0,
            last_line: 1,
            last_column: 0,
            initial: true,
        }
    }

    /// The PHP array.
    pub fn to_array(self) -> PhpArray {
        let mut array = PhpArray::new();
        let entries = if self.initial {
            [
                ("first_line", self.first_line),
                ("first_column", self.first_column),
                ("last_line", self.last_line),
                ("last_column", self.last_column),
            ]
        } else {
            [
                ("first_line", self.first_line),
                ("last_line", self.last_line),
                ("first_column", self.first_column),
                ("last_column", self.last_column),
            ]
        };
        for (key, value) in entries {
            array.insert(key, Value::Int(value));
        }
        array
    }
}

/// `Lexer`.
#[derive(Debug, Clone)]
pub struct Lexer {
    input: Vec<u8>,
    done: bool,
    offset: usize,
    flags: i64,
    /// `$match`.
    pub matched: Vec<u8>,
    /// `$yylineno`.
    pub yylineno: i64,
    /// `$yyleng`.
    pub yyleng: usize,
    /// `$yytext`.
    pub yytext: Vec<u8>,
    /// `$yylloc`.
    pub yylloc: Location,
}

const fn is_word(byte: u8) -> bool {
    byte.is_ascii_alphanumeric() || byte == b'_'
}

const fn is_ws(byte: u8) -> bool {
    matches!(byte, b' ' | b'\t' | b'\n' | b'\r')
}

/// `\b` at `at` in `s`.
fn word_boundary(s: &[u8], at: usize) -> bool {
    let before = at > 0 && is_word(s[at - 1]);
    let after = s.get(at).is_some_and(|&b| is_word(b));
    before != after
}

/// The ends of `[0-9]+` from `at`, longest first (a greedy quantifier's
/// backtracking order); empty when there is no digit.
fn digit_run_ends(s: &[u8], at: usize) -> Vec<usize> {
    let n = s[at.min(s.len())..]
        .iter()
        .take_while(|b| b.is_ascii_digit())
        .count();
    (1..=n).rev().map(|k| at + k).collect()
}

/// Rule 2, `-?([0-9]|[1-9][0-9]+)(\.[0-9]+)?([eE][+-]?[0-9]+)?\b`: the
/// end of the match, trying the alternatives in PCRE's order.
fn number(s: &[u8], start: usize) -> Option<usize> {
    let mut at = start;
    if s.get(at) == Some(&b'-') {
        at += 1;
    }
    let mut integer_ends = Vec::new();
    if s.get(at).is_some_and(u8::is_ascii_digit) {
        integer_ends.push(at + 1);
    }
    if s.get(at).is_some_and(|b| (b'1'..=b'9').contains(b)) {
        integer_ends.extend(digit_run_ends(s, at + 1));
    }
    for integer_end in integer_ends {
        let mut fraction_ends = if s.get(integer_end) == Some(&b'.') {
            digit_run_ends(s, integer_end + 1)
        } else {
            Vec::new()
        };
        fraction_ends.push(integer_end);
        for fraction_end in fraction_ends {
            let mut exponent_ends = if matches!(s.get(fraction_end), Some(b'e' | b'E')) {
                let mut digits = fraction_end + 1;
                if matches!(s.get(digits), Some(b'+' | b'-')) {
                    digits += 1;
                }
                digit_run_ends(s, digits)
            } else {
                Vec::new()
            };
            exponent_ends.push(fraction_end);
            if let Some(&end) = exponent_ends.iter().find(|&&end| word_boundary(s, end)) {
                return Some(end);
            }
        }
    }
    None
}

/// Rule 3, `"(?>\\["bfnrt/\\]|\\u[a-fA-F0-9]{4}|[^\0-\x1f\\"]++)*+"`: a
/// string with its quotes (no backtracking: atomic and possessive).
fn string(s: &[u8], start: usize) -> Option<usize> {
    if s.get(start) != Some(&b'"') {
        return None;
    }
    let mut at = start + 1;
    loop {
        match s.get(at) {
            Some(b'\\') => match s.get(at + 1) {
                Some(b'"' | b'b' | b'f' | b'n' | b'r' | b't' | b'/' | b'\\') => at += 2,
                Some(b'u')
                    if s.len() >= at + 6 && s[at + 2..at + 6].iter().all(u8::is_ascii_hexdigit) =>
                {
                    at += 6;
                }
                _ => break,
            },
            Some(&b) if b > 0x1f && b != b'"' => at += 1,
            _ => break,
        }
    }
    (s.get(at) == Some(&b'"')).then_some(at + 1)
}

/// Rule 0, `[ \t\n\r]*(?:\n|(?!))\r?`: whitespace up to its last line
/// feed, and a carriage return after it.
fn break_line(s: &[u8], start: usize) -> Option<usize> {
    let run = s[start..].iter().take_while(|&&b| is_ws(b)).count();
    let last_line_feed = s[start..start + run].iter().rposition(|&b| b == b'\n')?;
    let mut end = start + last_line_feed + 1;
    if s.get(end) == Some(&b'\r') {
        end += 1;
    }
    Some(end)
}

fn literal(s: &[u8], start: usize, text: &[u8], boundary: bool) -> Option<usize> {
    let end = start + text.len();
    (s.get(start..end) == Some(text) && (!boundary || word_boundary(s, end))).then_some(end)
}

/// Rule `rule` at `start`: the end of its match.
fn rule_match(rule: usize, s: &[u8], start: usize) -> Option<usize> {
    match rule {
        0 => break_line(s, start),
        1 => {
            let run = s[start..].iter().take_while(|&&b| is_ws(b)).count();
            (run > 0).then_some(start + run)
        }
        2 => number(s, start),
        3 => string(s, start),
        4 => literal(s, start, b"{", false),
        5 => literal(s, start, b"}", false),
        6 => literal(s, start, b"[", false),
        7 => literal(s, start, b"]", false),
        8 => literal(s, start, b",", false),
        9 => literal(s, start, b":", false),
        10 => literal(s, start, b"true", true),
        11 => literal(s, start, b"false", true),
        12 => literal(s, start, b"null", true),
        // `\G$`: the end, or before a final line feed.
        13 => (start == s.len() || (start + 1 == s.len() && s[start] == b'\n')).then_some(start),
        14 => literal(s, start, b"//", false),
        15 => literal(s, start, b"/*", false),
        16 => literal(s, start, b"*/", false),
        // `.`
        _ => s.get(start).filter(|&&b| b != b'\n').map(|_| start + 1),
    }
}

/// `substr($s, $start, $length)` for in-range, non-negative arguments.
fn substr(s: &[u8], start: usize, length: usize) -> &[u8] {
    let start = start.min(s.len());
    &s[start..(start + length).min(s.len())]
}

impl Lexer {
    /// `new Lexer($flags)`.
    pub const fn new(flags: i64) -> Self {
        Self {
            input: Vec::new(),
            done: false,
            offset: 0,
            flags,
            matched: Vec::new(),
            yylineno: 0,
            yyleng: 0,
            yytext: Vec::new(),
            yylloc: Location::start(),
        }
    }

    /// `lex()`: the next symbol.
    pub fn lex(&mut self) -> Result<i64, ParsingException> {
        loop {
            let symbol = self.next()?;
            match symbol {
                T_SKIP_WHITESPACE | T_BREAK_LINE => {}
                T_COMMENT | T_OPEN_COMMENT => {
                    if self.flags & ALLOW_COMMENTS == 0 {
                        return Err(self.parse_error(&format!(
                            "Lexical error on line {}. Comments are not allowed.\n",
                            self.yylineno + 1
                        )));
                    }
                    self.skip_until(if symbol == T_COMMENT {
                        T_BREAK_LINE
                    } else {
                        T_CLOSE_COMMENT
                    })?;
                    if self.done {
                        // last symbol '/\G$/' before EOF
                        return Ok(14);
                    }
                }
                T_CLOSE_COMMENT => {
                    return Err(self.parse_error(&format!(
                        "Lexical error on line {}. Unexpected token.\n",
                        self.yylineno + 1
                    )));
                }
                _ => return Ok(symbol),
            }
        }
    }

    /// `setInput($input)`.
    pub fn set_input(&mut self, input: &[u8]) {
        self.input = input.to_vec();
        self.done = false;
        self.offset = 0;
        self.yylineno = 0;
        self.yyleng = 0;
        self.yytext.clear();
        self.matched.clear();
        self.yylloc = Location::start();
    }

    /// `showPosition()`.
    pub fn show_position(&self) -> Vec<u8> {
        if self.yylineno == 0 && self.offset == 1 && self.matched != b"{" {
            let mut out = self.matched.clone();
            out.extend_from_slice(b"...\n^");
            return out;
        }
        let pre: Vec<u8> = self
            .past_input()
            .into_iter()
            .filter(|&b| b != b'\n')
            .collect();
        let mut out = pre.clone();
        out.extend(self.upcoming_input().into_iter().filter(|&b| b != b'\n'));
        out.push(b'\n');
        out.extend(iter::repeat_n(b'-', pre.len().saturating_sub(1)));
        out.push(b'^');
        out
    }

    /// `getPastInput()`.
    pub fn past_input(&self) -> Vec<u8> {
        let past_length = self.offset - self.matched.len();
        let mut out = Vec::new();
        if past_length > 20 {
            out.extend_from_slice(b"...");
        }
        out.extend_from_slice(substr(
            &self.input,
            past_length.saturating_sub(20),
            past_length.min(20),
        ));
        out
    }

    /// `getUpcomingInput()`.
    pub fn upcoming_input(&self) -> Vec<u8> {
        let mut next = self.matched.clone();
        if next.len() < 20 {
            let more = substr(&self.input, self.offset, 20 - next.len()).to_vec();
            next.extend(more);
        }
        let mut out = substr(&next, 0, 20).to_vec();
        if next.len() > 20 {
            out.extend_from_slice(b"...");
        }
        out
    }

    /// `getFullUpcomingInput()`.
    pub fn full_upcoming_input(&self) -> Vec<u8> {
        let mut next = self.matched.clone();
        if next.first() == Some(&b'"') && next[1..].iter().all(|&b| b != b'"') {
            let len = self.input.len();
            let str_end = if len == self.offset {
                len
            } else {
                let find = |byte: u8| {
                    self.input
                        .get(self.offset + 1..)
                        .and_then(|rest| rest.iter().position(|&b| b == byte))
                        .map_or(len, |p| self.offset + 1 + p)
                };
                find(b'"').min(find(b'\n'))
            };
            next.extend_from_slice(&self.input[self.offset..str_end]);
        } else if next.len() < 20 {
            let more = substr(&self.input, self.offset, 20 - next.len()).to_vec();
            next.extend(more);
        }
        next
    }

    /// `parseError($str)`: the message with `showPosition()`.
    fn parse_error(&self, message: &str) -> ParsingException {
        let mut text = message.as_bytes().to_vec();
        text.extend(self.show_position());
        ParsingException::new(text, PhpArray::new())
    }

    /// `skipUntil($token)`.
    fn skip_until(&mut self, token: i64) -> Result<(), ParsingException> {
        let mut symbol = self.next()?;
        while symbol != token && !self.done {
            symbol = self.next()?;
        }
        Ok(())
    }

    /// `next()`.
    fn next(&mut self) -> Result<i64, ParsingException> {
        if self.done {
            return Ok(EOF);
        }
        if self.offset == self.input.len() {
            self.done = true;
        }
        self.yytext.clear();
        self.matched.clear();

        for rule in 0..RULES {
            if let Some(end) = rule_match(rule, &self.input, self.offset) {
                let matched = &self.input[self.offset..end];
                let lines: Vec<&[u8]> = matched.split(|&b| b == b'\n').skip(1).collect();
                let line_count = lines.len();
                let line_count = i64::try_from(line_count).unwrap_or(i64::MAX);
                self.yylineno += line_count;
                let width = |bytes: &[u8]| i64::try_from(bytes.len()).unwrap_or(i64::MAX);
                let last_column = match lines.last() {
                    Some(last) => width(last),
                    None => self.yylloc.last_column + width(matched),
                };
                self.yylloc = Location {
                    first_line: self.yylloc.last_line,
                    last_line: self.yylineno + 1,
                    first_column: self.yylloc.last_column,
                    last_column,
                    initial: false,
                };
                self.yytext.extend_from_slice(matched);
                self.matched.extend_from_slice(matched);
                self.yyleng = self.yytext.len();
                self.offset = end;
                return Ok(self.perform_action(rule));
            }
        }

        if self.offset == self.input.len() {
            return Ok(EOF);
        }
        Err(self.parse_error(&format!(
            "Lexical error on line {}. Unrecognized text.\n",
            self.yylineno + 1
        )))
    }

    /// `performAction($rule)`.
    fn perform_action(&mut self, rule: usize) -> i64 {
        match rule {
            0 => T_BREAK_LINE,
            1 => T_SKIP_WHITESPACE,
            2 => 6,
            3 => {
                self.yytext = substr(&self.yytext, 1, self.yyleng.saturating_sub(2)).to_vec();
                4
            }
            4 => 17,
            5 => 18,
            6 => 23,
            7 => 24,
            8 => 22,
            9 => 21,
            10 => 10,
            11 => 11,
            12 => 8,
            13 => 14,
            14 => T_COMMENT,
            15 => T_OPEN_COMMENT,
            16 => T_CLOSE_COMMENT,
            _ => T_INVALID,
        }
    }
}

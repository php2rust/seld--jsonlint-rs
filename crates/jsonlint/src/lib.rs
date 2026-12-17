//! Port of seld/jsonlint: [`json_parser::JsonParser`] parses JSON as
//! `json_decode()` does, and its errors ([`exception::ParsingException`])
//! say on which line the input went wrong and what was expected; options
//! detect or keep duplicate keys, allow comments and check UTF-8
//! ([`utf8_validator`]).
//!
//! JSON Lint copyright (c) Jordi Boggiano; distributed under MIT.
//!
//! Upstream: none

pub mod exception;
pub mod json_parser;
pub mod lexer;
pub mod utf8_validator;

pub use exception::{Error, Kind, ParsingException};
pub use json_parser::JsonParser;

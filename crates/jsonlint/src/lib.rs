//! An unofficial Rust port of
//! [seld/jsonlint](https://github.com/Seldaek/jsonlint) 1.12.5: a JSON parser
//! whose errors say on which line the input went wrong and what was expected.
//!
//! ```
//! use php2rs_seld_jsonlint::JsonParser;
//!
//! let mut parser = JsonParser::new();
//! assert!(parser.lint(br#"{"name": "demo"}"#, 0)?.is_none());
//!
//! let error = parser.lint(b"{\n  \"name\": demo\n}", 0)?.expect("an error");
//! assert!(error.message().starts_with(b"Parse error on line 2:"));
//! # Ok::<(), php2rs_seld_jsonlint::Error>(())
//! ```
//!
//! [`JsonParser::parse`] gives the value as `json_decode()` does, and
//! [`JsonParser::lint`] only the error. The flags of both are the constants of
//! [`json_parser`]: they detect or keep duplicate keys, allow comments and check
//! UTF-8.
//!
//! The [list of differences from PHP][differences] is in the repository.
//!
//! [differences]: https://github.com/php2rust/seld--jsonlint-rs/blob/main/docs/differences.md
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

//! The ported upstream tests (tests/*Test.php) and the recorded vectors,
//! built as one binary.
//!
//! Upstream: none

#![allow(
    clippy::expect_used,
    clippy::unwrap_used,
    non_snake_case,
    reason = "test code: PHPUnit's test names, and a panic is a test failure"
)]

mod json_parser_test;
mod recorded;
mod utf8_validator_test;

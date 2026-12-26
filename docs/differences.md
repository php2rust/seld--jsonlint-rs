# Differences from PHP

This is the complete list of the known differences between
`php2rs-seld-jsonlint` and `seld/jsonlint` 1.12.5. Each one has its
reason, and the test that fixes the behaviour of the port. "Types" in the last column
means that the compiler enforces it.

Review: tests and source compared with the PHP source on 2026-12-26
(`parity/ported-test-audit.tsv`). 6,484 parses, all 65,536 `\uXXXX` escapes and 3,007
inputs of `Utf8Validator` give the same results as PHP 8.4.27 (`tests/recorded.rs`).
Approved by the owner on 2026-12-26.

| No. | In PHP | In this port | Reason | Test |
|---|---|---|---|---|
| 1 | `parse()` throws a `ParsingException`, a subclass of it, an `InvalidArgumentException` or an `Error`. | It returns `Err` with the same class name, message and details. | Rust has no exceptions. | `recorded.rs::parse_matches_php` |
| 2 | `DuplicateKeyException` and `InvalidEncodingException` are subclasses of `ParsingException`. | There is one type, `ParsingException`, with a `kind()`. `key()` returns `None` for the base class, which has no `getKey()` in PHP. | Rust has no class inheritance. | `json_parser_test.rs::testDetectsKeyOverrides` |
| 3 | A program can extend `JsonParser` and `Lexer`. | They are structs. | Rust has no class inheritance. | Types |
| 4 | The package has the command `bin/jsonlint`. | There is only the library. | The command only reads the files and calls `lint()`. | None |
| 5 | PHP frees a value that is nested as deeply as `memory_limit` permits. | The parser reads the same depth. But a value nested some ten thousand levels deep can overflow a small thread stack when Rust frees, clones or compares it. | These operations of the value type are recursive. | `json_parser_test.rs::testParsesDeeplyNestedInputs` (20,000 levels) |

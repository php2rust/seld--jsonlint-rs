<a href="https://php2rust.io"><img src="https://raw.githubusercontent.com/php2rust/.github/main/php2rust.svg" alt="php2rust — PHP to Rust" width="360" height="88"></a>

[Website](https://php2rust.io) · [All projects](https://github.com/php2rust)

_php2rust is an independent project. It is not affiliated with, or endorsed by, the authors of the original PHP software._

# php2rs-seld-jsonlint

An unofficial Rust port of
[seld/jsonlint](https://github.com/Seldaek/jsonlint) 1.12.5: a JSON parser
whose errors say on which line the input went wrong and what was expected.

[Documentation](https://docs.rs/php2rs-seld-jsonlint) ·
[Source](https://github.com/php2rust/seld--jsonlint-rs/tree/main/crates/jsonlint) ·
[Original PHP package](https://github.com/Seldaek/jsonlint)

```toml
[dependencies]
php2rs-seld-jsonlint = "0.1.0"
```

```rust
use php2rs_seld_jsonlint::JsonParser;

let mut parser = JsonParser::new();
assert!(parser.lint(br#"{"name": "demo"}"#, 0)?.is_none());

let error = parser.lint(b"{\n  \"name\": demo\n}", 0)?.expect("an error");
assert!(error.message().starts_with(b"Parse error on line 2:"));
```

`JsonParser::parse()` gives a PHP value (objects as `stdClass`, or arrays with
`PARSE_TO_ASSOC`), and `lint()` gives only the `ParsingException`.

The crate version has two parts: the version of this crate, then the version of
seld/jsonlint that it ports. The known differences from PHP are in
[docs/differences.md](https://github.com/php2rust/seld--jsonlint-rs/blob/main/docs/differences.md).

Not affiliated with or endorsed by the JSON Lint project. See LICENSE and
LICENSE-UPSTREAM for the MIT licenses and copyright notices.

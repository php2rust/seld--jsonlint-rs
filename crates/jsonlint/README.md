# php2rs-seld-jsonlint

A Rust port of [seld/jsonlint](https://github.com/Seldaek/jsonlint) 1.12.5: a JSON
parser whose errors say where the input went wrong and what was expected
("Parse error on line 2: ... Expected one of: 'STRING', 'NUMBER', ..."). Options detect
or keep duplicate keys, allow comments and check UTF-8.

`JsonParser::parse()` gives a PHP value (objects as `stdClass`, or arrays with
`PARSE_TO_ASSOC`), and `lint()` gives only the `ParsingException`.

The crate version has two parts: the version of this crate, then the version of
seld/jsonlint that it ports. The known differences from PHP are in
[docs/differences.md](https://github.com/php2rust/seld--jsonlint-rs/blob/main/docs/differences.md).

Not affiliated with or endorsed by the JSON Lint project. See LICENSE and
LICENSE-UPSTREAM for the MIT licenses and copyright notices.

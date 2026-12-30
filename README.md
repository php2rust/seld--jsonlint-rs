<a href="https://php2rust.io"><img src="https://raw.githubusercontent.com/php2rust/.github/main/php2rust.svg" alt="php2rust — PHP to Rust" width="360" height="88"></a>

[Website](https://php2rust.io) · [All projects](https://github.com/php2rust)

_php2rust is an independent project. It is not affiliated with, or endorsed by, the authors of the original PHP software._

# seld--jsonlint-rs

## Purpose

The main purpose of php2rust is to support the migration of applications
built on PHP's Symfony framework to Rust. The long-term goal is to replace
all non-Rust code in those applications while preserving application behavior.

Dependencies are ported as separate projects to keep the code modular,
reduce complexity, and make each component easier to develop and maintain.

**These ports are migration components, not drop-in replacements for PHP
packages.** They provide building blocks for converting applications to Rust;
they are not intended to be installed in an existing PHP application as
package substitutes. Supported behavior is limited to each project's
documented scope.

An unofficial Rust port of [seld/jsonlint](https://github.com/Seldaek/jsonlint) 1.12.5, the JSON parser whose errors say where the input went wrong ("Parse error on line 2: ... Expected one of: 'STRING', 'NUMBER', ..."), with its options for duplicate keys, comments and UTF-8 validation. symfony/serializer's `JsonDecode` uses it for `json_decode_detailed_errors`. The upstream revision is pinned in `parity/packages.tsv`; `parity/classes/` lists every upstream file and whether it is ported.

The crate is `php2rs-seld-jsonlint` (library `php2rs_seld_jsonlint`); the old name `seld-jsonlint` forwards to it (`old-name/`). `JsonParser::parse()` gives a PHP `Value` (objects as `stdClass`, or arrays with `PARSE_TO_ASSOC`), `lint()` the `ParsingException` only. The lexer's PCRE rules are small matchers that give PCRE's match; 6,484 parses (upstream's test inputs and generated mutations of them, every flag set), all 65,536 `\uXXXX` escapes and 3,007 `Utf8Validator` inputs are recorded from PHP 8.4.27 (`oracle/recorders/json_parser.php`, `crates/jsonlint/tests/data/json_parser.json`).

The known differences from PHP are in [docs/differences.md](docs/differences.md).

## Status

| Package | Tests | Ported | n/a | Pending |
|---|---:|---:|---:|---:|
| seld/jsonlint | 38 | 36 | 2 | 0 |
| **Total** | 38 | 36 | 2 | 0 |

The two `n/a` tests run only before PHP 7.1.

## Checks

There is no hosted CI. Run every gate locally, from any directory:

```sh
python scripts/port_check.py
```

It runs `cargo +nightly fmt --check` (rustfmt.toml has nightly-only options),
clippy with `-D warnings` with and without `--all-features`,
`cargo test --workspace --all-features`, the script tests and the sources,
parity and classes checks. It reuses `dev_check.py full`. Every check runs
even after a failure; the failures are listed at the end.

Not affiliated with or endorsed by the JSON Lint project. See LICENSE and LICENSE-UPSTREAM for copyright and license notices.

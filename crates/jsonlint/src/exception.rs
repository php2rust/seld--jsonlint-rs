//! The exceptions of seld/jsonlint: [`ParsingException`] and its two
//! subclasses, `DuplicateKeyException` and `InvalidEncodingException`
//! ([`Kind`]), and [`Error`], what `JsonParser::parse()` throws.
//!
//! Upstream: seld/jsonlint src/Seld/JsonLint/ParsingException.php src/Seld/JsonLint/DuplicateKeyException.php src/Seld/JsonLint/InvalidEncodingException.php

use std::{error, fmt};

use php2rs_compatibility_tools::value::{Key, PhpArray, Value};

/// The class of a [`ParsingException`].
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Kind {
    /// `Seld\JsonLint\ParsingException`.
    Parsing,
    /// `Seld\JsonLint\DuplicateKeyException`.
    DuplicateKey,
    /// `Seld\JsonLint\InvalidEncodingException`.
    InvalidEncoding,
}

impl Kind {
    /// The PHP class name.
    pub const fn class(self) -> &'static str {
        match self {
            Self::Parsing => "Seld\\JsonLint\\ParsingException",
            Self::DuplicateKey => "Seld\\JsonLint\\DuplicateKeyException",
            Self::InvalidEncoding => "Seld\\JsonLint\\InvalidEncodingException",
        }
    }
}

/// `ParsingException` (or a subclass, see [`Kind`]): a message, which
/// quotes the input and so is a byte string, and the details array.
#[derive(Debug, Clone, PartialEq)]
pub struct ParsingException {
    kind: Kind,
    message: Vec<u8>,
    details: PhpArray,
}

impl ParsingException {
    /// `new ParsingException($message, $details)`.
    pub fn new(message: impl Into<Vec<u8>>, details: PhpArray) -> Self {
        Self {
            kind: Kind::Parsing,
            message: message.into(),
            details,
        }
    }

    /// `new DuplicateKeyException($message, $key, $details)`: `$details`
    /// gets the `key`.
    pub fn duplicate_key(message: impl Into<Vec<u8>>, key: Value, details: PhpArray) -> Self {
        Self::with_key(Kind::DuplicateKey, message.into(), key, details)
    }

    /// `new InvalidEncodingException($message, $key, $details)`:
    /// `$details` gets the `key`.
    pub fn invalid_encoding(message: impl Into<Vec<u8>>, key: &str, details: PhpArray) -> Self {
        Self::with_key(
            Kind::InvalidEncoding,
            message.into(),
            Value::from(key),
            details,
        )
    }

    fn with_key(kind: Kind, message: Vec<u8>, key: Value, mut details: PhpArray) -> Self {
        details.insert("key", key);
        Self {
            kind,
            message,
            details,
        }
    }

    /// The exception's class.
    pub const fn kind(&self) -> Kind {
        self.kind
    }

    /// `$e instanceof $class`, for the three classes and `\Exception`.
    pub fn instance_of(&self, class: &str) -> bool {
        let class = class.trim_start_matches('\\');
        class.eq_ignore_ascii_case(self.kind.class())
            || class.eq_ignore_ascii_case(Kind::Parsing.class())
            || class.eq_ignore_ascii_case("Exception")
            || class.eq_ignore_ascii_case("Throwable")
    }

    /// `getMessage()`.
    pub fn message(&self) -> &[u8] {
        &self.message
    }

    /// `getDetails()`.
    pub const fn details(&self) -> &PhpArray {
        &self.details
    }

    /// `getKey()` of a `DuplicateKeyException` or an
    /// `InvalidEncodingException`; `None` for a plain `ParsingException`,
    /// which has no such method.
    pub fn key(&self) -> Option<&Value> {
        match self.kind {
            Kind::Parsing => None,
            Kind::DuplicateKey | Kind::InvalidEncoding => self.details.get(&Key::from("key")),
        }
    }
}

impl fmt::Display for ParsingException {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(&String::from_utf8_lossy(&self.message))
    }
}

impl error::Error for ParsingException {}

/// What `JsonParser::parse()` throws.
#[derive(Debug, Clone, PartialEq)]
pub enum Error {
    /// A `ParsingException` (or a subclass).
    Parsing(ParsingException),
    /// `\InvalidArgumentException`: the flags are inconsistent.
    InvalidArgument(String),
    /// A PHP `\Error` raised while building the value (an `[]` append to
    /// a `__duplicates__` member that is not an array): its class and
    /// message.
    Php {
        /// The class (`Error`).
        class: &'static str,
        /// The message.
        message: String,
    },
}

impl Error {
    /// The PHP class of the throwable.
    pub const fn class(&self) -> &'static str {
        match self {
            Self::Parsing(e) => e.kind.class(),
            Self::InvalidArgument(_) => "InvalidArgumentException",
            Self::Php { class, .. } => class,
        }
    }

    /// `getMessage()`.
    pub fn message(&self) -> Vec<u8> {
        match self {
            Self::Parsing(e) => e.message.clone(),
            Self::InvalidArgument(message) | Self::Php { message, .. } => {
                message.clone().into_bytes()
            }
        }
    }
}

impl From<ParsingException> for Error {
    fn from(e: ParsingException) -> Self {
        Self::Parsing(e)
    }
}

impl fmt::Display for Error {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Parsing(e) => e.fmt(f),
            Self::InvalidArgument(message) | Self::Php { message, .. } => f.write_str(message),
        }
    }
}

impl error::Error for Error {}

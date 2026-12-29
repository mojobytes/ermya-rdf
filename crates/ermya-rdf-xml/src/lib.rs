//! Original, bounded RDF/XML codec. No storage or network access.

mod iri;
mod names;
mod parser;
mod serializer;
mod xml;
mod xml_literal;

pub use parser::{parse, parse_with_guard};
pub use serializer::serialize;

/// Resource limits enforced before accepting an entire graph or output.
#[derive(Clone, Copy, Debug)]
pub struct Limits {
    /// Maximum UTF-8 bytes in the input, serialized output or XMLLiteral expansion.
    pub max_bytes: usize,
    /// Maximum emitted triples, including collection and reification statements.
    pub max_triples: usize,
    /// Maximum XML element depth, counting the root as one.
    pub max_depth: usize,
}

impl Default for Limits {
    fn default() -> Self {
        Self {
            max_bytes: 16 * 1024 * 1024,
            max_triples: 100_000,
            max_depth: 128,
        }
    }
}

/// A rejected document or output. Locations are one-based when available.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct Error {
    pub message: String,
    pub line: Option<usize>,
    pub column: Option<usize>,
}

impl Error {
    pub(crate) fn new(message: impl Into<String>) -> Self {
        Self {
            message: message.into(),
            line: None,
            column: None,
        }
    }
}

impl std::fmt::Display for Error {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match (self.line, self.column) {
            (Some(line), Some(column)) => {
                write!(f, "{} at line {line}, column {column}", self.message)
            }
            _ => f.write_str(&self.message),
        }
    }
}
impl std::error::Error for Error {}

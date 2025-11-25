// Utils module
// Utility functions and error types

use thiserror::Error;

#[derive(Error, Debug)]
pub enum CodeGraphError {
    #[error("Parse error: {0}")]
    ParseError(String),

    #[error("Graph error: {0}")]
    GraphError(String),

    #[error("IO error: {0}")]
    IoError(#[from] std::io::Error),

    #[error("Tree-sitter error: {0}")]
    TreeSitterError(#[from] tree_sitter::LanguageError),
}

pub type Result<T> = std::result::Result<T, CodeGraphError>;

// P2P CodeGraph Library
// Graph-based code intelligence for Java

pub mod agent;
pub mod cli;
pub mod graph;
pub mod parser;
pub mod utils;

// Re-exports for convenience
pub use graph::CodeGraph;
pub use parser::Parser;

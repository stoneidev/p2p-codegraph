// CLI module
// Command-line interface for codegraph

use clap::{Parser, Subcommand};
use std::path::PathBuf;

#[derive(Parser)]
#[command(name = "codegraph")]
#[command(about = "Graph-based code intelligence for Java", long_about = None)]
#[command(version)]
pub struct Cli {
    #[command(subcommand)]
    pub command: Commands,

    #[arg(short, long, global = true)]
    pub verbose: bool,
}

#[derive(Subcommand)]
pub enum Commands {
    /// Parse a single Java file
    Parse {
        #[arg(value_name = "FILE")]
        file: PathBuf,

        #[arg(short, long)]
        json: bool,
    },

    /// Initialize graph for entire project
    Init {
        #[arg(short, long, default_value = ".")]
        path: PathBuf,

        #[arg(long, default_value = "neo4j://127.0.0.1:7687")]
        neo4j_uri: String,

        #[arg(long, default_value = "neo4j")]
        neo4j_user: String,

        #[arg(long, default_value = "neo4j")]
        neo4j_password: String,

        #[arg(long, default_value = "stoni-graph-db")]
        neo4j_database: String,
    },

    /// Show graph statistics
    Stats {
        #[arg(long)]
        detailed: bool,

        #[arg(short, long)]
        path: Option<PathBuf>,
    },

    /// Query the graph
    Query { query: String },
}

use anyhow::{Context, Result};
use clap::Parser as ClapParser;
use codegraph::{
    cli::{Cli, Commands},
    graph::{CodeGraph, GraphBuilder, Neo4jClient, Neo4jConfig},
    parser::Parser,
};
use std::ffi::OsStr;
use std::fs;
use std::path::{Path, PathBuf};
use tracing_subscriber;

#[tokio::main]
async fn main() -> Result<()> {
    // Initialize logger
    tracing_subscriber::fmt::init();
    load_env_file().ok();

    // Parse CLI arguments
    let cli = Cli::parse();

    // Route to handlers
    match cli.command {
        Commands::Parse { file, json } => {
            let mut parser = Parser::new()?;
            let parsed = parser.parse_file(&file)?;

            if json {
                println!("{}", serde_json::to_string_pretty(&parsed)?);
            } else {
                println!("File: {}", file.display());
                println!("Package: {:?}", parsed.package);
                println!("Imports: {}", parsed.imports.len());
                println!("Classes: {}", parsed.classes.len());

                for class in &parsed.classes {
                    println!("\nClass: {} (line {})", class.name, class.line);
                    println!("  Methods: {}", class.methods.len());
                    for method in &class.methods {
                        println!(
                            "    - {} {} (line {})",
                            method.return_type, method.name, method.line
                        );
                    }
                }
            }
        }
        Commands::Init {
            path,
            neo4j_uri,
            neo4j_user,
            neo4j_password,
            neo4j_database,
        } => {
            handle_init(path, neo4j_uri, neo4j_user, neo4j_password, neo4j_database).await?;
        }
        Commands::Stats { detailed, path } => {
            handle_stats(detailed, path).await?;
        }
        Commands::Query { query } => {
            println!("Query: {}", query);
            println!("(Not implemented yet - Epic 6)");
        }
    }

    Ok(())
}

async fn handle_init(
    path: PathBuf,
    neo4j_uri: String,
    neo4j_user: String,
    neo4j_password: String,
    neo4j_database: String,
) -> Result<()> {
    println!("프로젝트 초기화 경로: {}", path.display());
    let project_root = path
        .canonicalize()
        .with_context(|| format!("경로를 확인할 수 없습니다: {}", path.display()))?;

    let config = Neo4jConfig::new(neo4j_uri, neo4j_user, neo4j_password, neo4j_database);
    let client = Neo4jClient::connect(config.clone()).await?;
    client.verify_connection().await?;
    println!("Neo4j 연결 성공: {} (DB: {})", config.uri, config.database);

    config
        .write_env_file(".env")
        .context(".env 파일 업데이트 실패")?;

    let java_files = collect_java_files(&project_root)?;
    if java_files.is_empty() {
        println!("⚠️  Java 파일을 찾지 못했습니다. 그래프를 비운 상태로 저장합니다.");
    }

    let mut parser = Parser::new()?;
    let mut graph = CodeGraph::new();
    
    // Phase 1: Parse all files and collect
    let mut parsed_files = Vec::new();
    for file in &java_files {
        let parsed = parser.parse_file(file)?;
        parsed_files.push(parsed);
    }
    
    // Phase 2: Add all nodes first (classes, methods, imports) WITHOUT CALLS edges
    for parsed in &parsed_files {
        GraphBuilder::ingest_file_nodes_only(&mut graph, parsed);
    }
    
    // Phase 3: Add CALLS edges now that all nodes exist
    for parsed in &parsed_files {
        GraphBuilder::ingest_file(&mut graph, parsed);
    }

    let project_id = project_root.display().to_string();
    client.clear_project(&project_id).await?;
    client.persist_graph(&project_id, &graph).await?;
    println!(
        "Neo4j에 {}개 노드와 {}개 엣지를 저장했습니다. (프로젝트 ID: {})",
        graph.node_count(),
        graph.edge_count(),
        project_id
    );

    Ok(())
}

fn collect_java_files(root: &Path) -> Result<Vec<PathBuf>> {
    let mut files = Vec::new();
    visit_dir(root, &mut files)?;
    Ok(files)
}

fn visit_dir(dir: &Path, files: &mut Vec<PathBuf>) -> Result<()> {
    for entry in fs::read_dir(dir)? {
        let entry = entry?;
        let path = entry.path();
        if path.is_dir() {
            visit_dir(&path, files)?;
        } else if is_java_file(&path) {
            files.push(path);
        }
    }
    Ok(())
}

fn is_java_file(path: &Path) -> bool {
    path.extension()
        .and_then(OsStr::to_str)
        .map(|ext| ext.eq_ignore_ascii_case("java"))
        .unwrap_or(false)
}

async fn handle_stats(detailed: bool, path: Option<PathBuf>) -> Result<()> {
    // Load Neo4j config from .env
    let config = Neo4jConfig::from_env()
        .context("Neo4j 설정을 찾을 수 없습니다. 먼저 'codegraph init'를 실행하세요.")?;

    let client = Neo4jClient::connect(config).await?;

    // Get project directory
    let project_root = if let Some(p) = path {
        p.canonicalize()
            .with_context(|| format!("경로를 확인할 수 없습니다: {}", p.display()))?
    } else {
        std::env::current_dir().context("현재 디렉토리를 확인할 수 없습니다")?
    };
    let project_id = project_root.display().to_string();

    let stats = client.get_stats(&project_id).await?;

    println!("📊 Graph Statistics");
    println!("━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━");
    println!("Project: {}", project_id);
    println!("Files: {}", stats.file_count);
    println!("Total Nodes: {}", stats.total_nodes);
    println!("Total Edges: {}", stats.total_edges);

    if detailed {
        println!("\n📦 Nodes by Type:");
        let mut node_types: Vec<_> = stats.node_counts.iter().collect();
        node_types.sort_by_key(|(_, count)| std::cmp::Reverse(**count));
        for (node_type, count) in node_types {
            println!("  {} {}: {}", get_node_icon(node_type), node_type, count);
        }

        println!("\n🔗 Edges by Type:");
        let mut edge_types: Vec<_> = stats.edge_counts.iter().collect();
        edge_types.sort_by_key(|(_, count)| std::cmp::Reverse(**count));
        for (edge_type, count) in edge_types {
            println!("  {} {}: {}", get_edge_icon(edge_type), edge_type, count);
        }
    } else {
        // Summary view
        let class_count = stats.node_counts.get("Class").unwrap_or(&0);
        let method_count = stats.node_counts.get("Method").unwrap_or(&0);
        let import_count = stats.node_counts.get("Import").unwrap_or(&0);

        println!(
            "Nodes: Classes: {}, Methods: {}, Imports: {}",
            class_count, method_count, import_count
        );

        let calls = stats.edge_counts.get("CALLS").unwrap_or(&0);
        let imports = stats.edge_counts.get("IMPORTS").unwrap_or(&0);
        let contains = stats.edge_counts.get("CONTAINS").unwrap_or(&0);

        println!(
            "Edges: Calls: {}, Imports: {}, Contains: {}",
            calls, imports, contains
        );
    }

    Ok(())
}

fn get_node_icon(node_type: &str) -> &'static str {
    match node_type {
        "Class" => "📦",
        "Method" => "⚡",
        "Function" => "⚡",
        "Import" => "📥",
        _ => "•",
    }
}

fn get_edge_icon(edge_type: &str) -> &'static str {
    match edge_type {
        "CALLS" => "📞",
        "IMPORTS" => "📥",
        "CONTAINS" => "📦",
        "EXTENDS" => "⬆️",
        "IMPLEMENTS" => "🔌",
        _ => "→",
    }
}

fn load_env_file() -> Result<()> {
    let env_path = Path::new(".env");
    if !env_path.exists() {
        return Ok(());
    }

    let content = fs::read_to_string(env_path)?;
    for line in content.lines() {
        let trimmed = line.trim();
        if trimmed.is_empty() || trimmed.starts_with('#') {
            continue;
        }

        if let Some((key, value)) = trimmed.split_once('=') {
            std::env::set_var(key.trim(), value.trim());
        }
    }

    Ok(())
}

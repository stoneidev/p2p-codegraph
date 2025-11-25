# P2P CodeGraph - Project Structure Guide

## Overview

이 문서는 p2p-codegraph 프로젝트의 디렉토리 구조와 각 파일의 역할을 설명합니다.

---

## Root Directory

```
p2p-codegraph/
├── Cargo.toml              # Rust 프로젝트 설정 및 dependencies
├── Cargo.lock              # Dependency lock file (auto-generated)
├── .gitignore              # Git ignore patterns
├── README.md               # 프로젝트 소개 및 컨셉 설명
├── ROADMAP.md              # Epic별 개발 계획
│
├── documents/              # 프로젝트 문서
├── src/                    # 소스 코드
├── tests/                  # 통합 테스트
├── benches/                # 성능 벤치마크
├── examples/               # 예제 코드
└── .codegraph/             # 런타임 데이터 (gitignore)
```

---

## documents/ - 프로젝트 문서

```
documents/
├── ADR-001-rust-technology-stack.md    # Architecture Decision Record
├── ARCHITECTURE.md                      # 전체 아키텍처 설명
├── PROJECT-STRUCTURE.md                 # 이 파일
├── API.md                               # API 문서 (Future)
└── CONTRIBUTING.md                      # 기여 가이드 (Future)
```

### ADR (Architecture Decision Records)

중요한 기술적 결정을 문서화합니다.

**형식:**
- **Status**: Accepted/Proposed/Deprecated
- **Context**: 배경 및 문제 상황
- **Decision**: 내린 결정
- **Consequences**: 결과 (장점/단점)

**작성 시점:**
- 기술 스택 변경
- 주요 설계 결정
- Trade-off가 있는 선택

---

## src/ - 소스 코드

### src/main.rs ✅ **구현 완료**

**실제 구현된 코드**:

```rust
// CLI 애플리케이션 진입점 (EPIC 1-2)
use anyhow::{Context, Result};
use clap::Parser as ClapParser;
use codegraph::{
    cli::{Cli, Commands},
    graph::{CodeGraph, GraphBuilder, Neo4jClient, Neo4jConfig},
    parser::Parser,
};

#[tokio::main]
async fn main() -> Result<()> {
    // Initialize logger
    tracing_subscriber::fmt::init();
    
    // Load .env file
    load_env_file().ok();

    // Parse CLI arguments
    let cli = Cli::parse();

    // Route to handlers
    match cli.command {
        Commands::Parse { file, json } => {
            // 단일 파일 파싱 ✅
            let mut parser = Parser::new()?;
            let parsed = parser.parse_file(&file)?;
            // Output formatting...
        }
        Commands::Init { path, neo4j_uri, neo4j_user, neo4j_password, neo4j_database } => {
            // 전체 프로젝트 초기화 ✅
            handle_init(path, neo4j_uri, neo4j_user, neo4j_password, neo4j_database).await?;
        }
        Commands::Stats { detailed, path } => {
            // 통계 출력 ✅ (EPIC 2)
            handle_stats(detailed, path).await?;
        }
        Commands::Query { query } => {
            println!("(Not implemented yet - Epic 6)");
        }
    }

    Ok(())
}
```

**주요 핸들러**:
- `handle_init()`: 프로젝트 스캔 → 파싱 → Graph 구축 → Neo4j 저장
- `handle_stats()`: Neo4j에서 통계 조회 및 출력
- `collect_java_files()`: 재귀적 Java 파일 수집
- `load_env_file()`: .env 파일 로드

### src/lib.rs
```rust
// Library root
// - 모듈 선언
// - 공개 API exports

pub mod parser;
pub mod graph;
pub mod agent;
pub mod cli;
pub mod utils;

// Re-exports
pub use parser::Parser;
pub use graph::CodeGraph;
```

---

### src/cli/ - CLI Layer ✅ **구현 완료**

**실제 파일 구조**:

```
src/cli/
└── mod.rs          # CLI 구조 정의 (clap) ✅
```

**Note**: `commands.rs`는 별도 파일 없이 `main.rs`에 핸들러 구현

#### mod.rs ✅ **실제 구현**

```rust
// CLI 구조 정의 (clap)
use clap::{Parser, Subcommand};
use std::path::PathBuf;

#[derive(Parser)]
#[command(name = "codegraph")]
#[command(about = "Graph-based code intelligence for Java")]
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
```

#### commands.rs
```rust
// 각 명령어의 실제 구현
pub async fn parse_file(path: PathBuf) -> Result<()> {
    let parser = Parser::new()?;
    let ast = parser.parse_file(&path)?;
    println!("{:#?}", ast);
    Ok(())
}

pub async fn init_project(path: PathBuf) -> Result<()> {
    // Scanner + Parser + GraphBuilder + Neo4j
}
```

**책임:**
- User input 검증
- 각 Engine 조율
- 결과 포맷팅 및 출력

---

### src/parser/ - Parser Engine ✅ **구현 완료**

**실제 파일 구조**:

```
src/parser/
└── mod.rs          # Parser, AST structures, visitor ✅ 통합 구현
```

**Note**: 초기 설계와 달리 모든 기능을 `mod.rs`에 통합 구현 (단순화)
- File scanner 기능 → `main.rs`의 `collect_java_files()`로 이동
- Parser pool → 향후 성능 개선시 구현 예정
- Java analyzer → `AstVisitor`에 통합

#### mod.rs ✅ **실제 구현**

```rust
use anyhow::{Context, Result};
use serde::{Deserialize, Serialize};
use std::path::Path;
use tree_sitter::{Parser as TsParser, Node as TsNode};

// Public exports
pub use self::{
    ClassDeclaration, Import, MethodCall, MethodDeclaration, 
    Parameter, ParsedFile, Parser
};

// Parser 구조
pub struct Parser {
    parser: TsParser,
}

impl Parser {
    pub fn new() -> Result<Self> {
        let mut parser = TsParser::new();
        parser
            .set_language(tree_sitter_java::language())
            .context("Failed to load Java grammar")?;
        Ok(Self { parser })
    }

    pub fn parse_file(&mut self, path: &Path) -> Result<ParsedFile> {
        let content = std::fs::read_to_string(path)?;
        let tree = self.parser.parse(&content, None)
            .context("Failed to parse file")?;
        
        let visitor = AstVisitor::new(&content);
        visitor.visit(tree.root_node())
    }
}

// AST 데이터 구조 (serde로 직렬화 가능)
#[derive(Debug, Default, Serialize, Deserialize)]
pub struct ParsedFile {
    pub package: Option<String>,
    pub imports: Vec<Import>,
    pub classes: Vec<ClassDeclaration>,
}

// ... (나머지 구조체들)
```

#### scanner.rs
```rust
// 파일 시스템 탐색
pub struct FileScanner {
    root: PathBuf,
    gitignore: Option<Gitignore>,
}

impl FileScanner {
    pub fn new(root: PathBuf) -> Self { ... }

    // Glob 패턴으로 파일 찾기
    pub fn scan(&self, pattern: &str) -> Result<Vec<PathBuf>> {
        // 1. Glob matching
        // 2. .gitignore filtering
        // 3. Sort by path
    }

    // Java 파일만 찾기
    pub fn scan_java_files(&self) -> Result<Vec<PathBuf>> {
        self.scan("**/*.java")
    }
}
```

#### pool.rs
```rust
// Rayon 기반 병렬 파싱
pub struct ParserPool {
    parsers: Vec<JavaParser>,  // Thread-local parsers
}

impl ParserPool {
    pub fn new(num_threads: usize) -> Result<Self> { ... }

    // 병렬 파싱
    pub fn parse_files(&self, files: &[PathBuf]) -> Vec<Result<ParsedFile>> {
        files.par_iter()
            .map(|file| self.parse_one(file))
            .collect()
    }
}
```

#### java.rs
```rust
// Java AST 파싱 (Tree-sitter)
pub struct JavaParser {
    parser: tree_sitter::Parser,
}

impl JavaParser {
    pub fn new() -> Result<Self> {
        let mut parser = tree_sitter::Parser::new();
        parser.set_language(tree_sitter_java::language())?;
        Ok(Self { parser })
    }

    pub fn parse(&mut self, source: &str) -> Result<ParsedFile> {
        let tree = self.parser.parse(source, None)?;
        let visitor = AstVisitor::new(source);
        visitor.visit(tree.root_node())
    }
}
```

#### visitor.rs
```rust
// AST 순회 및 정보 추출
pub struct AstVisitor<'a> {
    source: &'a str,
}

impl<'a> AstVisitor<'a> {
    pub fn visit(&self, node: Node) -> Result<ParsedFile> {
        let mut parsed = ParsedFile::default();

        // 재귀적으로 AST 순회
        self.visit_node(node, &mut parsed)?;

        Ok(parsed)
    }

    fn visit_node(&self, node: Node, parsed: &mut ParsedFile) -> Result<()> {
        match node.kind() {
            "class_declaration" => self.visit_class(node, parsed)?,
            "method_declaration" => self.visit_method(node, parsed)?,
            "import_declaration" => self.visit_import(node, parsed)?,
            _ => {
                // 재귀적으로 자식 노드 방문
                for child in node.children(&mut node.walk()) {
                    self.visit_node(child, parsed)?;
                }
            }
        }
        Ok(())
    }
}
```

#### ast.rs
```rust
// AST 데이터 구조
#[derive(Debug, Clone)]
pub struct ParsedFile {
    pub path: PathBuf,
    pub package: Option<String>,
    pub imports: Vec<Import>,
    pub classes: Vec<ClassDeclaration>,
}

#[derive(Debug, Clone)]
pub struct ClassDeclaration {
    pub name: String,
    pub extends: Option<String>,
    pub implements: Vec<String>,
    pub modifiers: Vec<String>,
    pub methods: Vec<MethodDeclaration>,
    pub fields: Vec<FieldDeclaration>,
    pub line: u32,
}

#[derive(Debug, Clone)]
pub struct MethodDeclaration {
    pub name: String,
    pub return_type: String,
    pub parameters: Vec<Parameter>,
    pub modifiers: Vec<String>,
    pub calls: Vec<MethodCall>,  // 이 메소드가 호출하는 다른 메소드
    pub line: u32,
}
```

---

### src/graph/ - Graph Engine ✅ **구현 완료**

**실제 파일 구조**:

```
src/graph/
├── mod.rs          # CodeGraph, Node, Edge 정의 ✅
├── builder.rs      # GraphBuilder (AST → Graph) ✅
└── neo4j.rs        # Neo4jClient, Neo4jConfig, GraphStats ✅
```

**구현된 파일들**:
- `mod.rs`: 핵심 Graph 데이터 구조
- `builder.rs`: ParsedFile → CodeGraph 변환 로직
- `neo4j.rs`: Neo4j 연동, 통계 조회

**미구현** (향후):
- `analyzer.rs`: Pattern detection, metrics (Epic 5)
- `memory.rs`: 고급 인덱싱 (필요시 구현)

#### mod.rs ✅ **실제 구현**

```rust
use serde::{Deserialize, Serialize};
use std::collections::HashMap;

mod builder;
mod neo4j;

pub use builder::GraphBuilder;
pub use neo4j::{GraphStats, Neo4jClient, Neo4jConfig};

// CodeGraph 구조
pub struct CodeGraph {
    nodes: HashMap<String, Node>,
    edges: Vec<Edge>,
}

impl CodeGraph {
    pub fn new() -> Self {
        Self {
            nodes: HashMap::new(),
            edges: Vec::new(),
        }
    }

    pub fn add_node(&mut self, node: Node) {
        self.nodes.insert(node.id.clone(), node);
    }

    pub fn add_edge(&mut self, edge: Edge) {
        self.edges.push(edge);
    }

    pub fn node_count(&self) -> usize {
        self.nodes.len()
    }

    pub fn edge_count(&self) -> usize {
        self.edges.len()
    }

    pub fn nodes(&self) -> impl Iterator<Item = &Node> {
        self.nodes.values()
    }

    pub fn edges(&self) -> impl Iterator<Item = &Edge> {
        self.edges.iter()
    }
}

// Node, Edge, NodeType, EdgeType 정의...
```

#### node.rs
```rust
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Node {
    pub id: String,
    pub node_type: NodeType,
    pub name: String,
    pub file: String,
    pub line: u32,
    pub metadata: HashMap<String, Value>,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub enum NodeType {
    Package,
    Class,
    Method,
    Field,
    Import,
}

impl Node {
    pub fn new_class(name: String, file: String, line: u32) -> Self {
        Self {
            id: format!("class:{}", name),
            node_type: NodeType::Class,
            name,
            file,
            line,
            metadata: HashMap::new(),
        }
    }
}
```

#### edge.rs
```rust
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Edge {
    pub from: String,
    pub to: String,
    pub edge_type: EdgeType,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub enum EdgeType {
    Calls,       // Method → Method
    Extends,     // Class → Class
    Implements,  // Class → Interface
    Contains,    // Class → Method/Field
    Imports,     // Class → Class
    Uses,        // Method → Field
}
```

#### builder.rs ✅ **실제 구현**

```rust
use crate::graph::{CodeGraph, Edge, EdgeType, Node, NodeType};
use crate::parser::ParsedFile;

pub struct GraphBuilder;

impl GraphBuilder {
    pub fn ingest_file(graph: &mut CodeGraph, parsed: &ParsedFile) {
        let file_path = ""; // 실제로는 file path 전달 필요

        // 1. Import 노드 추가 ✅ (EPIC 2)
        for import in &parsed.imports {
            let import_id = format!("import:{}@{}:{}", import.path, file_path, import.line);
            let class_name = import.path.split('.').last()
                .unwrap_or(&import.path).to_string();
            
            let mut metadata = HashMap::new();
            metadata.insert("path".to_string(), 
                serde_json::Value::String(import.path.clone()));
            
            graph.add_node(Node {
                id: import_id,
                node_type: NodeType::Import,
                name: class_name,
                file: file_path.to_string(),
                line: import.line,
                metadata,
            });
        }

        // 2. Class 노드 추가
        for class in &parsed.classes {
            let class_id = format!("class:{}@{}", class.name, file_path);
            
            let mut metadata = HashMap::new();
            if let Some(pkg) = &parsed.package {
                metadata.insert("package".to_string(), 
                    serde_json::Value::String(pkg.clone()));
            }
            metadata.insert("modifiers".to_string(), 
                serde_json::to_value(&class.modifiers).unwrap());
            
            graph.add_node(Node {
                id: class_id.clone(),
                node_type: NodeType::Class,
                name: class.name.clone(),
                file: file_path.to_string(),
                line: class.line,
                metadata,
            });

            // 3. Method 노드 추가
            for method in &class.methods {
                let method_id = format!("method:{}.{}@{}:{}", 
                    class.name, method.name, file_path, method.line);
                
                let mut metadata = HashMap::new();
                metadata.insert("return_type".to_string(), 
                    serde_json::Value::String(method.return_type.clone()));
                metadata.insert("parameters".to_string(), 
                    serde_json::to_value(&method.parameters).unwrap());
                
                graph.add_node(Node {
                    id: method_id.clone(),
                    node_type: NodeType::Method,
                    name: method.name.clone(),
                    file: file_path.to_string(),
                    line: method.line,
                    metadata,
                });

                // CONTAINS edge (Class → Method)
                graph.add_edge(Edge {
                    from: class_id.clone(),
                    to: method_id.clone(),
                    edge_type: EdgeType::Contains,
                });

                // CALLS edges ✅ (EPIC 1)
                for call in &method.calls {
                    let target_id = format!("method:{}@{}:{}", 
                        call.method_name, file_path, call.line);
                    graph.add_edge(Edge {
                        from: method_id.clone(),
                        to: target_id,
                        edge_type: EdgeType::Calls,
                    });
                }
            }

            // 4. EXTENDS edge
            if let Some(parent) = &class.extends {
                let parent_id = format!("class:{}@{}", parent, file_path);
                graph.add_edge(Edge {
                    from: class_id.clone(),
                    to: parent_id,
                    edge_type: EdgeType::Extends,
                });
            }

            // 5. IMPLEMENTS edges
            for interface in &class.implements {
                let interface_id = format!("class:{}@{}", interface, file_path);
                graph.add_edge(Edge {
                    from: class_id.clone(),
                    to: interface_id,
                    edge_type: EdgeType::Implements,
                });
            }

            // 6. IMPORTS edges ✅ (EPIC 2)
            for import in &parsed.imports {
                let import_id = format!("import:{}@{}:{}", 
                    import.path, file_path, import.line);
                graph.add_edge(Edge {
                    from: class_id.clone(),
                    to: import_id,
                    edge_type: EdgeType::Imports,
                });
            }
        }
    }
}
```

#### memory.rs
```rust
// In-memory graph (HashMap 기반)
pub struct InMemoryGraph {
    nodes: HashMap<String, Node>,
    edges: Vec<Edge>,

    // Indexes for fast lookup
    class_index: HashMap<String, Vec<String>>,
    method_index: HashMap<String, Vec<String>>,
}

impl InMemoryGraph {
    pub fn new() -> Self { ... }

    pub fn add_node(&mut self, node: Node) {
        let id = node.id.clone();
        self.nodes.insert(id.clone(), node.clone());

        // Update indexes
        match node.node_type {
            NodeType::Class => {
                self.class_index.entry(node.name.clone())
                    .or_default()
                    .push(id);
            }
            // ...
        }
    }

    // Fast lookup
    pub fn find_class(&self, name: &str) -> Option<&Node> {
        self.class_index.get(name)
            .and_then(|ids| ids.first())
            .and_then(|id| self.nodes.get(id))
    }
}
```

#### neo4j.rs ✅ **실제 구현**

```rust
use crate::graph::CodeGraph;
use anyhow::{Context, Result};
use neo4rs::{query, ConfigBuilder, Graph};
use std::{collections::BTreeMap, env, fs, path::Path};

// Neo4j 설정
#[derive(Debug, Clone)]
pub struct Neo4jConfig {
    pub uri: String,
    pub username: String,
    pub password: String,
    pub database: String,
}

impl Neo4jConfig {
    pub fn new(...) -> Self { ... }
    pub fn from_env() -> Result<Self> { ... }
    pub fn write_env_file(&self, env_path: impl AsRef<Path>) -> Result<()> { ... }
}

// Neo4j 클라이언트
pub struct Neo4jClient {
    graph: Graph,
    config: Neo4jConfig,
}

impl Neo4jClient {
    pub async fn connect(config: Neo4jConfig) -> Result<Self> {
        let sanitized_uri = config.sanitized_uri();
        let builder = ConfigBuilder::default()
            .uri(sanitized_uri)
            .user(config.username.clone())
            .password(config.password.clone())
            .db(config.database.clone())
            .build()?;

        let graph = Graph::connect(builder).await?;
        Ok(Self { graph, config })
    }

    pub async fn verify_connection(&self) -> Result<()> {
        self.graph
            .run(query("RETURN 1 as ok"))
            .await
            .context("Neo4j connectivity check failed")
    }

    pub async fn clear_project(&self, project_id: &str) -> Result<()> {
        let cypher = "MATCH (n:CodeNode {project_id: $project_id}) DETACH DELETE n";
        self.graph
            .run(query(cypher).param("project_id", project_id.to_string()))
            .await?;
        Ok(())
    }

    pub async fn persist_graph(&self, project_id: &str, code_graph: &CodeGraph) -> Result<()> {
        let mut txn = self.graph.start_txn().await?;

        // Batch node insertion
        for node in code_graph.nodes() {
            let metadata = serde_json::to_string(&node.metadata)?;
            let label = node.node_type.label();
            let cypher = format!(
                "MERGE (n:CodeNode:{label} {{id: $id}})
                 SET n.name = $name, n.file = $file, n.line = $line,
                     n.project_id = $project_id, n.node_type = $node_type,
                     n.metadata = $metadata"
            );

            txn.run(
                query(&cypher)
                    .param("id", node.id.clone())
                    .param("name", node.name.clone())
                    .param("file", node.file.clone())
                    .param("line", node.line as i64)
                    .param("project_id", project_id.to_string())
                    .param("node_type", label)
                    .param("metadata", metadata),
            ).await?;
        }

        // Batch edge insertion
        for edge in code_graph.edges() {
            let rel_type = edge.edge_type.rel_type();
            let cypher = format!(
                "MATCH (source:CodeNode {{id: $from}}), (target:CodeNode {{id: $to}})
                 MERGE (source)-[rel:{rel_type}]->(target)
                 SET rel.project_id = $project_id"
            );

            txn.run(
                query(&cypher)
                    .param("from", edge.from.clone())
                    .param("to", edge.to.clone())
                    .param("project_id", project_id.to_string()),
            ).await?;
        }

        txn.commit().await?;
        Ok(())
    }

    // 통계 조회 ✅ (EPIC 2)
    pub async fn get_stats(&self, project_id: &str) -> Result<GraphStats> {
        // Node count by type
        let node_count_query = "
            MATCH (n:CodeNode {project_id: $project_id})
            RETURN n.node_type as type, count(n) as count
        ";
        
        let mut result = self.graph
            .execute(query(node_count_query).param("project_id", project_id.to_string()))
            .await?;

        let mut node_counts = HashMap::new();
        let mut total_nodes = 0;
        
        while let Some(row) = result.next().await? {
            let node_type: String = row.get("type")?;
            let count: i64 = row.get("count")?;
            node_counts.insert(node_type, count as usize);
            total_nodes += count as usize;
        }

        // Edge count by type...
        // File count...

        Ok(GraphStats {
            project_id: project_id.to_string(),
            total_nodes,
            total_edges,
            file_count,
            node_counts,
            edge_counts,
        })
    }
}

// 통계 구조
#[derive(Debug)]
pub struct GraphStats {
    pub project_id: String,
    pub total_nodes: usize,
    pub total_edges: usize,
    pub file_count: usize,
    pub node_counts: HashMap<String, usize>,
    pub edge_counts: HashMap<String, usize>,
}
```

---

### src/agent/ - AI Agent Engine (Epic 8)

```
src/agent/
├── mod.rs          # 모듈 공개 API
├── intent.rs       # 자연어 → Intent
├── location.rs     # Insertion point 찾기 ⭐
├── context.rs      # Context 추출
├── generator.rs    # LLM 호출
└── inserter.rs     # 코드 삽입
```

#### location.rs (핵심!)
```rust
// 삽입 위치 결정 로직
pub struct LocationFinder {
    graph: Arc<CodeGraph>,
}

impl LocationFinder {
    pub async fn find_insertion_point(
        &self,
        intent: &Intent,
    ) -> Result<InsertionPoint> {

        // 1. 관련 노드 찾기
        let related = self.find_related_nodes(intent)?;

        // 2. 패턴 분석
        let patterns = self.analyze_patterns(&related)?;

        // 3. 전략 결정
        let strategy = self.decide_strategy(intent, &patterns)?;

        // 4. 구체적 위치
        match strategy {
            Strategy::ExtendExisting(class_id) => {
                self.find_method_insertion_line(&class_id)
            }
            Strategy::CreateNew => {
                self.determine_new_file_path(intent)
            }
            // ...
        }
    }

    fn find_related_nodes(&self, intent: &Intent) -> Result<Vec<Node>> {
        // Graph query
        let mut related = Vec::new();

        // 도메인 키워드로 찾기
        for keyword in &intent.domain {
            if let Some(nodes) = self.graph.find_by_name_contains(keyword) {
                related.extend(nodes);
            }
        }

        // 1-hop neighbors
        let neighbors = self.graph.get_neighbors(&related, 1);
        related.extend(neighbors);

        Ok(related)
    }
}
```

---

### src/utils/ - 유틸리티

```
src/utils/
├── mod.rs
├── logger.rs       # Logging 설정
├── config.rs       # Configuration
└── error.rs        # Error types
```

#### error.rs
```rust
// 프로젝트 전역 에러 타입
use thiserror::Error;

#[derive(Error, Debug)]
pub enum CodeGraphError {
    #[error("Parse error: {0}")]
    ParseError(String),

    #[error("Graph error: {0}")]
    GraphError(String),

    #[error("Neo4j error: {0}")]
    Neo4jError(#[from] neo4rs::Error),

    #[error("IO error: {0}")]
    IoError(#[from] std::io::Error),
}

pub type Result<T> = std::result::Result<T, CodeGraphError>;
```

---

## tests/ - 통합 테스트

```
tests/
├── parser_test.rs      # Parser 통합 테스트
├── graph_test.rs       # Graph 통합 테스트
└── e2e_test.rs         # End-to-end 테스트
```

### parser_test.rs
```rust
use codegraph::parser::Parser;

#[test]
fn test_parse_simple_class() {
    let source = r#"
        public class HelloWorld {
            public void sayHello() {
                System.out.println("Hello");
            }
        }
    "#;

    let mut parser = Parser::new().unwrap();
    let parsed = parser.parse_string(source).unwrap();

    assert_eq!(parsed.classes.len(), 1);
    assert_eq!(parsed.classes[0].name, "HelloWorld");
    assert_eq!(parsed.classes[0].methods.len(), 1);
}
```

---

## benches/ - 성능 벤치마크

```
benches/
├── parsing_bench.rs
└── graph_bench.rs
```

### parsing_bench.rs
```rust
use criterion::{black_box, criterion_group, criterion_main, Criterion};
use codegraph::parser::Parser;

fn parse_benchmark(c: &mut Criterion) {
    let source = std::fs::read_to_string("test_data/Sample.java").unwrap();

    c.bench_function("parse 500 LOC", |b| {
        b.iter(|| {
            let mut parser = Parser::new().unwrap();
            parser.parse_string(black_box(&source))
        })
    });
}

criterion_group!(benches, parse_benchmark);
criterion_main!(benches);
```

**실행:**
```bash
cargo bench
```

---

## examples/ - 예제 코드

```
examples/
├── parse_single_file.rs
├── build_graph.rs
└── query_graph.rs
```

### parse_single_file.rs
```rust
use codegraph::parser::Parser;

fn main() {
    let mut parser = Parser::new().unwrap();
    let parsed = parser.parse_file("Sample.java").unwrap();

    println!("Classes: {}", parsed.classes.len());
    for class in &parsed.classes {
        println!("  - {}", class.name);
    }
}
```

**실행:**
```bash
cargo run --example parse_single_file
```

---

## .codegraph/ - 런타임 데이터

```
.codegraph/              # gitignore에 추가
├── graph.json           # Cached graph (optional)
├── config.toml          # User configuration
└── logs/
    └── codegraph.log    # Application logs
```

### config.toml
```toml
[neo4j]
uri = "bolt://localhost:7687"
user = "neo4j"
password = "password"

[parser]
num_threads = 8
max_file_size = 10485760  # 10MB

[agent]
llm_provider = "anthropic"  # or "openai"
api_key_env = "ANTHROPIC_API_KEY"
model = "claude-3-5-sonnet-20241022"
```

---

## Cargo.toml - Dependencies

```toml
[package]
name = "codegraph"
version = "0.1.0"
edition = "2021"
authors = ["stoni"]

[dependencies]
# Parser
tree-sitter = "0.20"
tree-sitter-java = "0.20"

# Graph DB
neo4rs = "0.7"

# Async runtime
tokio = { version = "1.35", features = ["full"] }

# Parallelism
rayon = "1.8"

# CLI
clap = { version = "4.4", features = ["derive"] }

# Serialization
serde = { version = "1.0", features = ["derive"] }
serde_json = "1.0"

# Logging
tracing = "0.1"
tracing-subscriber = "0.3"

# Error handling
thiserror = "1.0"
anyhow = "1.0"

# HTTP client (for LLM API)
reqwest = { version = "0.11", features = ["json"] }

[dev-dependencies]
criterion = "0.5"
tempfile = "3.8"

[[bench]]
name = "parsing_bench"
harness = false
```

---

## .gitignore

```gitignore
# Rust
/target
Cargo.lock  # 라이브러리는 포함, 바이너리는 제외

# IDE
.idea/
.vscode/
*.swp

# Runtime
.codegraph/
*.log

# OS
.DS_Store
Thumbs.db

# Neo4j
data/
logs/
```

---

## Development Workflow

### 1. 새 기능 추가

```bash
# 1. 브랜치 생성
git checkout -b feature/epic-1-graph-builder

# 2. 코드 작성
vim src/graph/builder.rs

# 3. 테스트 작성
vim tests/graph_test.rs

# 4. 테스트 실행
cargo test

# 5. 벤치마크 (필요시)
cargo bench

# 6. 포맷 및 린트
cargo fmt
cargo clippy

# 7. 커밋
git add .
git commit -m "feat: implement graph builder"
```

### 2. 코드 리뷰 체크리스트

- [ ] 모든 테스트 통과
- [ ] `cargo clippy` 경고 없음
- [ ] 문서화 주석 작성
- [ ] 성능 목표 달성 (벤치마크)
- [ ] 메모리 누수 체크 (valgrind)

### 3. 릴리스

```bash
# 버전 업데이트
vim Cargo.toml  # version = "0.2.0"

# 빌드 (최적화)
cargo build --release

# 바이너리 위치
./target/release/codegraph

# 배포
cargo publish  # (crates.io)
```

---

## Module Dependency Graph

```
main.rs
  ↓
cli/ ──→ parser/ ──→ graph/ ──→ neo4j
  ↓        ↓           ↓
  └────→ agent/ ─────┘
           ↓
         (LLM API)
```

**의존성 규칙:**
1. `cli/` → 모든 모듈 사용 가능
2. `agent/` → `parser/`, `graph/` 사용
3. `parser/` → 독립적 (의존성 최소)
4. `graph/` → `parser/` 결과만 의존

---

## Performance Monitoring

### Cargo.toml에 profile 추가

```toml
[profile.release]
opt-level = 3
lto = true
codegen-units = 1

[profile.bench]
inherits = "release"
```

### Flamegraph로 프로파일링

```bash
cargo install flamegraph
cargo flamegraph --bin codegraph -- init ./test-project
```

---

## 요약

| 디렉토리 | 책임 | 핵심 파일 |
|----------|------|-----------|
| `src/cli/` | 사용자 인터페이스 | `commands.rs` |
| `src/parser/` | Java 파싱 | `java.rs`, `visitor.rs` |
| `src/graph/` | Graph 관리 | `builder.rs`, `neo4j.rs` |
| `src/agent/` | AI 기능 | `location.rs` ⭐ |
| `tests/` | 품질 보증 | `e2e_test.rs` |
| `documents/` | 문서화 | `ARCHITECTURE.md` |

**핵심 파일:**
1. `src/agent/location.rs` - 삽입 위치 결정 (차별점)
2. `src/parser/java.rs` - Java 파싱
3. `src/graph/builder.rs` - Graph 구축
4. `src/graph/neo4j.rs` - Neo4j 연동

---

## Implementation Status Summary

| Module | Status | Epic | Files |
|--------|--------|------|-------|
| `src/cli/` | ✅ 완료 | 1-2 | `mod.rs` |
| `src/parser/` | ✅ 완료 | 1-2 | `mod.rs` |
| `src/graph/` | ✅ 완료 | 1-2 | `mod.rs`, `builder.rs`, `neo4j.rs` |
| `src/agent/` | 🚧 미구현 | 8 | - |
| `src/metrics/` | 🚧 미구현 | 5 | - |
| `src/query/` | 🚧 미구현 | 6 | - |
| `src/web/` | 🚧 미구현 | 3 | - |

**구현 완료된 CLI 명령어**:
- ✅ `codegraph parse <file> [--json]`
- ✅ `codegraph init --path <path> [--neo4j-*]`
- ✅ `codegraph stats --path <path> [--detailed]`
- 🚧 `codegraph query <query>` (미구현)

**실제 프로젝트 구조**:

```
p2p-codegraph/
├── Cargo.toml              # Dependencies
├── .gitignore              # Git ignore (.env 포함)
├── .env                    # Neo4j config (gitignore)
├── README.md               # 프로젝트 소개
├── ROADMAP.md              # Epic 개발 계획
│
├── documents/              # 프로젝트 문서
│   ├── ARCHITECTURE.md     # 아키텍처 문서
│   ├── PROJECT-STRUCTURE.md # 이 파일
│   └── ADR-001-rust-technology-stack.md
│
├── src/                    # 소스 코드
│   ├── main.rs             # ✅ CLI entry point
│   ├── lib.rs              # ✅ Library root
│   ├── cli/                # ✅ CLI layer
│   │   └── mod.rs
│   ├── parser/             # ✅ Parser engine
│   │   └── mod.rs
│   └── graph/              # ✅ Graph engine
│       ├── mod.rs
│       ├── builder.rs
│       └── neo4j.rs
│
├── examples/               # 예제 파일
│   └── Sample.java         # ✅ 테스트용
│
└── test-project/           # ✅ 복잡한 테스트 프로젝트 (EPIC 2)
    └── src/
        ├── models/         # User, Admin
        ├── services/       # UserService, AuthService
        ├── controllers/    # UserController
        └── utils/          # Validator
```

---

**Last Updated**: 2025-11-25
**Version**: 0.2.0

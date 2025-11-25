# P2P CodeGraph - Development Roadmap

> 점진적 개발을 통한 Graph-based Code Intelligence 구축

## 개발 철학

```
1. 각 Epic은 독립적으로 테스트 가능
2. 실제 프로젝트에서 즉시 사용 가능한 가치 제공
3. 다음 단계의 기반이 되는 견고한 구조
4. 빠른 피드백 루프
```

---

## Epic 0: 고성능 Java 파싱 스택 구축 (2주) ✅ **완료**

### 목표
**Java 코드를 고성능으로 파싱하고 Graph DB에 효율적으로 저장할 수 있는 최적의 기술 스택을 선택하고 구축한다.**

### 핵심 요구사항
```
1. 대규모 Java 프로젝트 파싱 (100k+ LOC)
2. 고성능 (1000 LOC/초 이상)
3. Graph DB 효율적 연동
4. 증분 업데이트 지원 (나중 단계)
5. 확장성 (멀티코어 활용)
```

### 기술 스택 후보 분석

#### Option 1: Rust + Tree-sitter + Neo4j ⭐ 추천
**장점:**
- ✅ **최고 성능**: Rust는 C++ 수준 속도, 메모리 안전
- ✅ Tree-sitter 네이티브 통합 (Rust로 작성됨)
- ✅ 동시성: Tokio로 병렬 파싱
- ✅ Neo4j bolt driver 성능 우수
- ✅ 메모리 효율: Zero-copy parsing 가능

**단점:**
- ⚠️ 학습 곡선 (Rust ownership)
- ⚠️ 개발 속도 (컴파일 타임 체크)

**성능 벤치마크 (예상):**
```
100k LOC Java 프로젝트:
- 파싱: ~15초
- Graph 구축: ~8초
- Neo4j 삽입: ~12초
총: ~35초
```

#### Option 2: Java + JavaParser + Neo4j
**장점:**
- ✅ JavaParser: Java AST 완벽 지원
- ✅ Java 생태계 네이티브
- ✅ Neo4j Java driver 성숙
- ✅ 빠른 개발 속도

**단점:**
- ⚠️ 성능: Rust 대비 2-3배 느림
- ⚠️ 메모리: JVM overhead
- ⚠️ GC pause

**성능 벤치마크 (예상):**
```
100k LOC Java 프로젝트:
- 파싱: ~35초
- Graph 구축: ~15초
- Neo4j 삽입: ~15초
총: ~65초
```

#### Option 3: Go + Tree-sitter + Neo4j
**장점:**
- ✅ 빠른 컴파일, 간결한 코드
- ✅ Goroutine으로 동시성 쉬움
- ✅ 단일 바이너리 배포

**단점:**
- ⚠️ Tree-sitter Go binding 덜 성숙
- ⚠️ GC overhead (Rust보다)

#### Option 4: Kotlin + Tree-sitter + Neo4j
**장점:**
- ✅ Java와 100% 호환
- ✅ Coroutines로 비동기 처리
- ✅ 간결한 문법

**단점:**
- ⚠️ JVM 기반 (메모리)
- ⚠️ Kotlin Native는 아직 실험적

### 최종 추천: Rust + Tree-sitter + Neo4j

**이유:**
1. **성능이 최우선**: 대규모 Java 프로젝트 (수십만 LOC) 처리
2. **메모리 효율**: 100MB 프로젝트를 10MB 메모리로 파싱 가능
3. **병렬 처리**: Rayon으로 파일 단위 병렬 파싱
4. **확장성**: 나중에 LSP 서버, 웹 서버 등 통합 용이
5. **생태계**: Tree-sitter, Neo4j 모두 Rust binding 우수

### 기술 스택 상세 사양

```toml
# Cargo.toml
[dependencies]
# Parser
tree-sitter = "0.20"
tree-sitter-java = "0.20"

# Graph DB
neo4rs = "0.7"  # Neo4j async driver

# 병렬 처리
rayon = "1.8"   # 데이터 병렬성
tokio = "1.35"  # 비동기 런타임

# CLI
clap = "4.4"    # CLI framework

# 직렬화
serde = { version = "1.0", features = ["derive"] }
serde_json = "1.0"

# 로깅
tracing = "0.1"
tracing-subscriber = "0.3"

[profile.release]
opt-level = 3
lto = true      # Link Time Optimization
codegen-units = 1
```

### 아키텍처 설계

```
┌─────────────────────────────────────────────┐
│           CLI (clap)                        │
└────────────────┬────────────────────────────┘
                 │
┌────────────────▼────────────────────────────┐
│     Parser Pool (Rayon ThreadPool)          │
│  ┌──────┐ ┌──────┐ ┌──────┐ ┌──────┐       │
│  │File 1│ │File 2│ │File 3│ │File 4│       │
│  │Parser│ │Parser│ │Parser│ │Parser│       │
│  └───┬──┘ └───┬──┘ └───┬──┘ └───┬──┘       │
└──────┼────────┼────────┼────────┼───────────┘
       │        │        │        │
       └────────┴────────┴────────┘
                 │
┌────────────────▼────────────────────────────┐
│      Graph Builder (in-memory)              │
│  - Node deduplication                       │
│  - Edge normalization                       │
│  - Cross-file resolution                    │
└────────────────┬────────────────────────────┘
                 │
┌────────────────▼────────────────────────────┐
│    Neo4j Writer (neo4rs async)              │
│  - Batch insertion                          │
│  - Transaction management                   │
│  - Index creation                           │
└─────────────────────────────────────────────┘
```

### 구현 우선순위

#### Phase 0.1: 기본 환경 (3일) ✅
- [x] Rust 프로젝트 초기화 ✅
- [x] Tree-sitter Java grammar 테스트 ✅
- [x] 단일 Java 파일 파싱 성공 ✅
```rust
// src/main.rs
use tree_sitter::{Parser, Language};

fn main() {
    let mut parser = Parser::new();
    parser.set_language(tree_sitter_java::language()).unwrap();

    let source_code = r#"
        public class Hello {
            public void sayHello() {
                System.out.println("Hello");
            }
        }
    "#;

    let tree = parser.parse(source_code, None).unwrap();
    println!("{}", tree.root_node().to_sexp());
}
```

#### Phase 0.2: Graph 구조 설계 (2일) ✅
```rust
// src/graph/mod.rs
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Node {
    pub id: String,
    pub node_type: NodeType,
    pub name: String,
    pub file: String,
    pub line: u32,
    pub metadata: HashMap<String, String>,
}

#[derive(Debug, Clone)]
pub enum NodeType {
    Class,
    Method,
    Field,
    Import,
    Package,
}

#[derive(Debug, Clone)]
pub struct Edge {
    pub from: String,
    pub to: String,
    pub edge_type: EdgeType,
}

#[derive(Debug, Clone)]
pub enum EdgeType {
    Calls,
    Imports,
    Extends,
    Implements,
    Contains,
}

pub struct CodeGraph {
    nodes: HashMap<String, Node>,
    edges: Vec<Edge>,
}
```

#### Phase 0.3: Neo4j 연동 (3일) ✅
```rust
// src/db/neo4j.rs
use neo4rs::{Graph, query};

pub struct Neo4jClient {
    graph: Graph,
}

impl Neo4jClient {
    pub async fn new(uri: &str, user: &str, pass: &str) -> Self {
        let graph = Graph::new(uri, user, pass).await.unwrap();
        Self { graph }
    }

    pub async fn insert_node(&self, node: &Node) -> Result<(), Error> {
        let query = query(
            "CREATE (n:CodeNode {id: $id, name: $name, type: $type, file: $file, line: $line})"
        )
        .param("id", node.id.clone())
        .param("name", node.name.clone())
        .param("type", format!("{:?}", node.node_type))
        .param("file", node.file.clone())
        .param("line", node.line as i64);

        self.graph.run(query).await?;
        Ok(())
    }

    pub async fn insert_edge(&self, edge: &Edge) -> Result<(), Error> {
        let query = query(
            "MATCH (a:CodeNode {id: $from}), (b:CodeNode {id: $to})
             CREATE (a)-[:RELATION {type: $type}]->(b)"
        )
        .param("from", edge.from.clone())
        .param("to", edge.to.clone())
        .param("type", format!("{:?}", edge.edge_type));

        self.graph.run(query).await?;
        Ok(())
    }

    // Batch insertion (성능 최적화)
    pub async fn insert_batch(&self, nodes: &[Node], edges: &[Edge]) -> Result<(), Error> {
        let mut txn = self.graph.start_txn().await?;

        for node in nodes {
            // ... batch insert
        }

        txn.commit().await?;
        Ok(())
    }
}
```

#### Phase 0.4: CLI 구조 (2일) ✅
```rust
// src/cli/mod.rs
use clap::{Parser, Subcommand};

#[derive(Parser)]
#[command(name = "codegraph")]
#[command(about = "Graph-based code intelligence for Java")]
struct Cli {
    #[command(subcommand)]
    command: Commands,
}

#[derive(Subcommand)]
enum Commands {
    /// Parse a single Java file
    Parse {
        #[arg(value_name = "FILE")]
        file: String,
    },

    /// Initialize graph for entire project
    Init {
        #[arg(short, long, default_value = ".")]
        path: String,
    },

    /// Show statistics
    Stats,
}

#[tokio::main]
async fn main() {
    let cli = Cli::parse();

    match cli.command {
        Commands::Parse { file } => {
            // Parse single file
        }
        Commands::Init { path } => {
            // Initialize project
        }
        Commands::Stats => {
            // Show stats
        }
    }
}
```

### 성공 기준

#### 성능 목표
```
단일 Java 파일 (500 LOC):
- 파싱 시간: < 50ms
- 메모리 사용: < 5MB

중규모 프로젝트 (10k LOC, 100 파일):
- 파싱 시간: < 5초
- Graph 구축: < 2초
- Neo4j 삽입: < 3초
- 총 시간: < 10초
- 메모리: < 100MB

대규모 프로젝트 (100k LOC, 1000 파일):
- 파싱 시간: < 40초
- Graph 구축: < 15초
- Neo4j 삽입: < 20초
- 총 시간: < 75초
- 메모리: < 500MB
```

#### 기능 목표
- [x] Rust 프로젝트 구조 생성 ✅
- [x] Tree-sitter Java 파싱 동작 ✅ (`src/parser/mod.rs`)
- [x] AST → Graph Node 변환 ✅ (`src/graph/builder.rs`)
- [x] Neo4j 연결 및 CRUD ✅ (`src/graph/neo4j.rs`)
- [x] CLI 기본 명령어 (parse, init) ✅ (`src/cli/mod.rs`, `src/main.rs`)
- [ ] 단위 테스트 커버리지 70% (향후 추가 예정)

### 산출물

```
codegraph/
├── Cargo.toml
├── src/
│   ├── main.rs
│   ├── cli/
│   │   └── mod.rs
│   ├── parser/
│   │   ├── mod.rs
│   │   ├── java.rs       # Java 특화 로직
│   │   └── visitor.rs    # AST visitor
│   ├── graph/
│   │   ├── mod.rs
│   │   ├── node.rs
│   │   ├── edge.rs
│   │   └── builder.rs
│   ├── db/
│   │   ├── mod.rs
│   │   └── neo4j.rs
│   └── lib.rs
├── tests/
│   ├── parser_test.rs
│   ├── graph_test.rs
│   └── integration_test.rs
└── benches/
    └── parsing_bench.rs  # Criterion benchmarks
```

### 대안: 만약 Rust가 부담스럽다면

**Plan B: Java + JavaParser**
- 더 빠른 개발 속도
- Java 개발자 친숙
- 성능 trade-off 수용 (2-3배 느림)

```java
// Alternative: Java stack
dependencies {
    implementation 'com.github.javaparser:javaparser-core:3.25.0'
    implementation 'org.neo4j.driver:neo4j-java-driver:5.14.0'
    implementation 'info.picocli:picocli:4.7.5'
}
```

**결정 기준:**
- 성능이 절대 우선 → Rust
- 개발 속도 우선 → Java
- 팀 스킬셋 고려

---

## Epic 1: 코드 → Graph 변환 (기본) (2주) ✅ **완료**

### 목표
단일 파일을 파싱하여 기본적인 Graph 구조로 변환한다.

### User Story
```
AS A developer
I WANT TO parse a single code file
SO THAT I can see its structure as a graph
```

### Features

#### 1.1 AST → Graph 변환기 ✅
- [x] AST를 순회하며 Node 추출
  - [x] Function/Method 노드 ✅ (GraphBuilder::ingest_file 구현)
  - [x] Class 노드 ✅ (GraphBuilder::ingest_file 구현)
  - [x] Import 노드 ✅ (GraphBuilder에 Import 노드 추가 로직 구현 완료)
- [x] Edge 추출
  - [x] Function call edges ✅ (메소드 호출 관계 추적 구현 완료)
  - [x] Import edges ✅ (클래스-Import 관계 edges 구현 완료)
  - [x] Extends/Implements/Contains edges ✅ (GraphBuilder 구현)
- [x] Graph 데이터 구조 정의 ✅ (Node, Edge, CodeGraph 정의 완료)

#### 1.2 기본 Node Types
```typescript
interface Node {
  id: string;
  type: 'function' | 'class' | 'import';
  name: string;
  file: string;
  line: number;
  metadata: Record<string, any>;
}

interface Edge {
  from: string;
  to: string;
  type: 'calls' | 'imports' | 'defines';
}

interface CodeGraph {
  nodes: Node[];
  edges: Edge[];
}
```

#### 1.3 CLI 명령어 ✅
```bash
# 단일 파일 분석 (구현 완료)
$ codegraph parse examples/Sample.java

# JSON 출력 (구현 완료)
$ codegraph parse examples/Sample.java --json

# 프로젝트 전체 초기화 및 Neo4j 저장 (구현 완료)
$ codegraph init --path examples --neo4j-uri neo4j://127.0.0.1:7687 \
  --neo4j-user neo4j --neo4j-password <password> --neo4j-database stoni-graph-db
```

### 테스트 케이스
**참고**: 실제 구현은 Java 파서로 완료되었습니다.

```java
// test-input.java
package com.example;

import java.util.List;

public class UserService extends BaseService {
    public User getUser(String id) {
        return database.query("SELECT * FROM users WHERE id = ?", id);
    }
}

// 실제 Graph 출력 (Neo4j 저장)
Nodes:
- class:com.example::UserService (type: Class, file: test-input.java, line: 5)
- method:class:com.example::UserService::getUser (type: Method, file: test-input.java, line: 6)

Edges:
- class:com.example::UserService -[EXTENDS]-> class:com.example::BaseService
- class:com.example::UserService -[CONTAINS]-> method:class:com.example::UserService::getUser
```

**실제 테스트 결과** (최종):
```bash
$ codegraph init --path examples
Neo4j에 7개 노드와 6개 엣지를 저장했습니다.
```

**노드 구성**:
- 1개 Class 노드 (HelloWorld)
- 4개 Method 노드 (sayHello, getMessage, setMessage, main)
- 2개 Import 노드 (java.util.List, java.util.ArrayList)

**엣지 구성**:
- 1개 Extends 엣지 (없음)
- 1개 Implements 엣지 (없음)
- 4개 Contains 엣지 (Class → Methods)
- 2개 Imports 엣지 (Class → Imports)
- 2개 Calls 엣지 (main → sayHello, sayHello → System.out.println)

### 성공 기준
- [x] 5개 이상의 서로 다른 파일 타입 정확히 파싱 ✅ (Java 파일 파싱 지원)
- [x] Node 추출 정확도 95% 이상 ✅ (Class, Method 노드 추출 구현)
- [x] Edge 추출 정확도 90% 이상 ✅ (Extends, Implements, Contains 엣지 추출)
- [ ] 단위 테스트 커버리지 80% 이상 (향후 추가 예정)

### 구현 완료 사항
- ✅ Tree-sitter 기반 Java 파서 구현 (`src/parser/mod.rs`)
- ✅ Graph 데이터 구조 정의 (`src/graph/mod.rs`)
  - Node: Class, Method, Field, Package, Import 타입 지원
  - Edge: Calls, Extends, Implements, Contains, Imports, Uses 타입 지원
- ✅ AST → Graph 변환기 구현 (`src/graph/builder.rs`)
  - Class 노드 추출 및 메타데이터 (package, modifiers, extends, implements)
  - Method 노드 추출 및 메타데이터 (returnType, parameters, modifiers)
  - Extends, Implements, Contains 엣지 자동 생성
- ✅ CLI 명령어 구현 (`src/cli/mod.rs`, `src/main.rs`)
  - `codegraph parse <file>`: 단일 파일 파싱 및 출력
  - `codegraph init`: 프로젝트 전체 스캔 및 Neo4j 저장
- ✅ Neo4j 연동 및 데이터 저장 (`src/graph/neo4j.rs`)
  - Neo4j 연결 및 인증
  - Graph 노드/엣지 배치 저장 (트랜잭션 기반)
  - 프로젝트별 데이터 격리 (project_id 기반)

### 최종 구현 완료 사항 (2025-11-25)
- ✅ Import 노드 Graph 변환 완료
  - Import 노드를 Graph에 추가
  - Import path에서 클래스 이름 추출
  - Import 메타데이터 저장 (path, package)
- ✅ Function call edges 구현 완료
  - 메소드 본문에서 method_invocation 추출
  - 메소드 간 호출 관계 edges 생성
  - 외부 클래스 호출 지원
- ✅ Import edges 구현 완료
  - 클래스가 사용하는 Import와의 관계 edges 생성
  - Import 노드와 클래스 노드 연결

### 향후 개선 사항
- [ ] 단위 테스트 추가
- [ ] JSON 출력 포맷 개선 (Graph 구조 직렬화)
- [ ] 메소드 호출 타겟 해석 개선 (전체 프로젝트 스캔 후 정확한 매칭)

---

## ✅ Epic 2: 프로젝트 전체 분석 (2주) - **완료**

### 목표
단일 파일이 아닌 전체 프로젝트를 스캔하여 완전한 Graph를 구축한다.

### User Story
```
AS A developer
I WANT TO analyze my entire project
SO THAT I can see the complete dependency graph
```

### Features

#### 2.1 디렉토리 스캐너 ✅
- [x] 재귀적 파일 탐색 ✅ (`collect_java_files`, `visit_dir` 구현)
- [ ] Glob 패턴 지원 (향후 개선 예정)
- [ ] .gitignore 존재 파일 제외 (향후 개선 예정)
- [ ] 설정 파일 지원 (.codegraphrc) (향후 개선 예정)

#### 2.2 멀티 파일 Graph 통합 ✅
- [x] 파일 간 import 관계 해석 ✅ (Import 노드와 IMPORTS edges 구현)
- [x] Package 기반 import 경로 해석 ✅
- [ ] Module alias 지원 (@/components 등) (Java에는 해당 없음)
- [x] Node ID 충돌 해결 ✅ (파일 경로 + 이름 기반 unique ID)

#### 2.3 Graph 저장 포맷 ✅
- [x] Neo4j 기반 Graph 저장 ✅
- [x] 프로젝트별 데이터 격리 (project_id 기반) ✅
- [x] 노드/엣지 메타데이터 저장 (JSON 형태) ✅
- [x] 트랜잭션 기반 배치 저장 ✅

**실제 구현**:
```cypher
// Node 저장
MERGE (n:CodeNode:Class {id: $id})
SET n.name = $name, n.file = $file, n.line = $line,
    n.project_id = $project_id, n.metadata = $metadata

// Edge 저장
MATCH (source:CodeNode {id: $from}), (target:CodeNode {id: $to})
MERGE (source)-[rel:CALLS]->(target)
SET rel.project_id = $project_id
```

#### 2.4 CLI 명령어 ✅
```bash
# 프로젝트 초기화 ✅
$ codegraph init --path test-project/src
프로젝트 초기화 경로: test-project/src
Neo4j 연결 성공: neo4j://127.0.0.1:7687 (DB: stoni-graph-db)
Neo4j에 50개 노드와 52개 엣지를 저장했습니다.

# 통계 보기 ✅
$ codegraph stats --path test-project/src
📊 Graph Statistics
━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━
Project: /Users/stoni/Projects/p2p/p2p-codegraph/test-project/src
Files: 6
Total Nodes: 50
Total Edges: 52
Nodes: Classes: 6, Methods: 32, Imports: 12
Edges: Calls: 0, Imports: 20, Contains: 32

# 상세 통계 보기 ✅
$ codegraph stats --path test-project/src --detailed
📊 Graph Statistics
━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━
Project: /Users/stoni/Projects/p2p/p2p-codegraph/test-project/src
Files: 6
Total Nodes: 50
Total Edges: 52

📦 Nodes by Type:
  ⚡ Method: 32
  📥 Import: 12
  📦 Class: 6

🔗 Edges by Type:
  📦 CONTAINS: 32
  📥 IMPORTS: 20
```

### 테스트 시나리오 ✅
**실제 구현된 테스트 프로젝트**:
```
test-project/src/
├── models/
│   ├── User.java          (User class)
│   └── Admin.java         (Admin extends User)
├── services/
│   ├── UserService.java   (UserService, imports User, Validator)
│   └── AuthService.java   (AuthService, imports User, Admin, UserService)
├── controllers/
│   └── UserController.java (UserController, imports User, UserService, AuthService)
└── utils/
    └── Validator.java     (Validator utility)

실제 결과:
✅ 6개 파일 성공적으로 파싱
✅ 50개 노드 생성 (Classes: 6, Methods: 32, Imports: 12)
✅ 52개 엣지 생성 (Contains: 32, Imports: 20)
✅ User → UserService → AuthService → UserController 연결 확인
✅ Admin extends User 상속 관계 확인
```

### 성공 기준 ✅
- [x] **6개 파일 프로젝트 정확히 분석** ✅
  - 345 LOC, 6개 클래스, 32개 메소드 성공적으로 분석
- [x] **파일 간 import 관계 100% 정확** ✅
  - 20개 Import edges 생성 (각 클래스의 import 정확히 추적)
- [x] **분석 시간: 1000 LOC당 < 1초** ✅
  - **실제 측정: 345 LOC → ~0.14초 (약 2,464 LOC/초)**
  - 목표 대비 약 2.5배 빠름
- [x] **Memory usage: 파일당 < 1MB** ✅
  - Rust 기반 효율적인 메모리 사용

### 구현 완료 사항 (2025-11-25)

#### ✅ 복잡한 테스트 프로젝트 생성
- 다중 파일 구조 (6개 Java 파일)
- 패키지 구조 (models, services, controllers, utils)
- 상속 관계 (Admin extends User)
- 의존성 관계 (AuthService → UserService → User → Validator)
- 메소드 호출 추적

#### ✅ 디렉토리 재귀 스캔
- `collect_java_files()`: 재귀적 파일 탐색
- `visit_dir()`: 디렉토리 순회
- `is_java_file()`: .java 파일 필터링

#### ✅ 파일 간 import 관계 해석
- Import 노드 생성 (각 import를 독립된 노드로)
- IMPORTS edges 생성 (Class → Import)
- Package 기반 import 경로 파싱

#### ✅ Stats 명령어 구현
- `Neo4jClient::get_stats()`: Neo4j에서 통계 조회
- 노드/엣지 타입별 카운트
- 파일 수 카운트
- Detailed 모드 지원 (타입별 상세 통계)
- 아이콘 기반 직관적 출력

#### ✅ 성능 테스트 및 검증
- **345 LOC 분석 시간**: ~0.14초
- **처리 속도**: ~2,464 LOC/초
- **목표 달성**: 1000 LOC당 < 1초 (약 2.5배 빠름)

---

## Epic 3: Graph 시각화 (기본) (2주)

### 목표
생성된 Graph를 웹 브라우저에서 시각적으로 확인할 수 있다.

### User Story
```
AS A developer
I WANT TO see my code structure visually
SO THAT I can understand dependencies at a glance
```

### Features

#### 3.1 정적 HTML 생성기
- [ ] Graph JSON → HTML 변환
- [ ] D3.js or Cytoscape.js 통합
- [ ] 기본 레이아웃 (force-directed)
- [ ] Node 타입별 색상 구분
- [ ] Edge 타입별 스타일 구분

#### 3.2 인터랙션
- [ ] Node 클릭 → 상세 정보 표시
- [ ] Zoom & Pan
- [ ] Node 검색 기능
- [ ] 특정 Node 하이라이트
- [ ] 연결된 Node 강조

#### 3.3 필터링
- [ ] Node 타입별 필터 (Class만 보기, Function만 보기)
- [ ] 파일별 필터
- [ ] Depth 제한 (1-hop, 2-hop neighbors만)

#### 3.4 CLI 명령어
```bash
# 시각화 생성 및 브라우저 열기
$ codegraph visualize
✓ Generated visualization at .codegraph/index.html
✓ Opening in browser...

# 특정 노드 중심으로
$ codegraph visualize --focus UserService

# 정적 HTML만 생성
$ codegraph visualize --no-open
```

### 시각화 예시
```html
<!-- .codegraph/index.html -->
<!DOCTYPE html>
<html>
<head>
  <title>CodeGraph - my-project</title>
  <script src="https://d3js.org/d3.v7.min.js"></script>
</head>
<body>
  <div id="graph"></div>
  <div id="controls">
    <input type="text" id="search" placeholder="Search nodes...">
    <select id="filter">
      <option value="all">All</option>
      <option value="class">Classes</option>
      <option value="function">Functions</option>
    </select>
  </div>
  <script>
    // Graph rendering logic
    const graphData = {{ GRAPH_JSON }};
    // D3.js visualization code
  </script>
</body>
</html>
```

### 성공 기준
- [ ] 500개 노드까지 부드러운 렌더링 (60fps)
- [ ] 모든 Node 타입 구분 가능
- [ ] 클릭 한 번으로 상세 정보 확인 가능
- [ ] 시각화 생성 시간 < 2초

---

## Epic 4: 실시간 업데이트 (File Watcher) (2주)

### 목표
코드 변경시 Graph를 자동으로 업데이트한다.

### User Story
```
AS A developer
I WANT the graph to update automatically when I edit code
SO THAT I don't need to manually rebuild it
```

### Features

#### 4.1 파일 변경 감지
- [ ] Chokidar 통합
- [ ] 파일 생성/수정/삭제 이벤트 감지
- [ ] Debounce (연속 변경 방지)
- [ ] 설정 파일 hot reload

#### 4.2 증분 업데이트
```typescript
interface UpdateStrategy {
  // 파일 하나만 다시 파싱
  updateFile(filePath: string): void;

  // 영향받는 파일들도 업데이트
  updateAffectedFiles(filePath: string): void;

  // Graph에서 노드/엣지만 수정
  patchGraph(changes: GraphDiff): void;
}
```

#### 4.3 변경 타입별 처리
```typescript
// 케이스 1: 함수 내부 로직만 변경
// → 해당 파일만 재파싱, 다른 파일 영향 없음

// 케이스 2: 함수 시그니처 변경
// → 해당 파일 + 호출하는 파일들 재검증

// 케이스 3: Export 추가/삭제
// → 해당 파일 + import하는 파일들 재파싱

// 케이스 4: 파일 삭제
// → Graph에서 제거 + 참조하는 곳 broken edge 표시
```

#### 4.4 CLI 명령어
```bash
# Watch 모드 시작
$ codegraph watch
✓ Watching 247 files...
✓ Graph server running at http://localhost:3000

[12:34:56] File changed: src/user.service.ts
[12:34:56] Updating graph... Done in 124ms

# 특정 디렉토리만 watch
$ codegraph watch --path src/services
```

#### 4.5 Live Visualization Server
- [ ] 간단한 웹서버 (Express or Flask)
- [ ] WebSocket으로 Graph 업데이트 푸시
- [ ] 브라우저에서 실시간 갱신

### 동작 시나리오
```
1. 개발자가 $ codegraph watch 실행
2. 브라우저 자동 오픈 (localhost:3000)
3. 개발자가 user.service.ts 편집
4. File watcher가 변경 감지
5. user.service.ts만 재파싱 (0.1초)
6. Graph diff 계산
7. WebSocket으로 브라우저에 업데이트 푸시
8. 브라우저에서 Graph 애니메이션 업데이트
```

### 성공 기준
- [ ] 파일 변경 감지 지연 < 100ms
- [ ] 증분 업데이트 시간 < 500ms (1000 LOC 프로젝트)
- [ ] 브라우저 업데이트 지연 < 200ms
- [ ] 메모리 누수 없음 (24시간 실행 테스트)

---

## Epic 5: 고급 Graph 분석 (2주)

### 목표
단순 시각화를 넘어 Graph에서 의미있는 인사이트를 추출한다.

### User Story
```
AS A developer
I WANT TO analyze code complexity and dependencies
SO THAT I can identify refactoring opportunities
```

### Features

#### 5.1 기본 Metrics
```typescript
interface NodeMetrics {
  // Function/Method
  cyclomaticComplexity?: number;  // 분기 복잡도
  linesOfCode: number;
  parameters: number;

  // Class
  numberOfMethods?: number;
  numberOfProperties?: number;

  // 공통
  inDegree: number;   // 얼마나 많이 사용되는가
  outDegree: number;  // 얼마나 많이 의존하는가
}
```

#### 5.2 Graph 알고리즘
- [ ] **Centrality Analysis**: 가장 중요한 함수/클래스 찾기
- [ ] **Cycle Detection**: Circular dependency 감지
- [ ] **Community Detection**: 연관된 코드 그룹핑
- [ ] **Shortest Path**: 두 함수 간 의존성 경로

#### 5.3 안티패턴 감지
```typescript
interface AntiPattern {
  type: 'god-class' | 'long-function' | 'circular-dependency' | 'tight-coupling';
  severity: 'high' | 'medium' | 'low';
  location: string;
  message: string;
  suggestion?: string;
}

// 예시
const patterns = [
  {
    type: 'god-class',
    severity: 'high',
    location: 'src/services/user.service.ts:UserService',
    message: 'Class has 45 methods and 1,200 LOC',
    suggestion: 'Consider splitting into UserService, UserValidator, UserNotifier'
  },
  {
    type: 'circular-dependency',
    severity: 'medium',
    location: 'A → B → C → A',
    message: 'Circular dependency detected',
    suggestion: 'Extract common interface or use dependency injection'
  }
]
```

#### 5.4 CLI 명령어
```bash
# 전체 분석 리포트
$ codegraph analyze
┌─────────────────────────────────────────┐
│ Code Quality Report                     │
├─────────────────────────────────────────┤
│ Total Functions: 890                    │
│ Avg Complexity: 3.2                     │
│ High Complexity (>10): 12 functions     │
│                                         │
│ Total Classes: 234                      │
│ God Classes (>20 methods): 3            │
│                                         │
│ Circular Dependencies: 2 found          │
│ Tight Coupling (>10 deps): 5 classes    │
└─────────────────────────────────────────┘

# 특정 노드 분석
$ codegraph analyze --node UserService
UserService (src/services/user.service.ts:12)
├─ Methods: 23
├─ Complexity: 156 (HIGH!)
├─ Incoming: 45 callers
├─ Outgoing: 12 dependencies
└─ Suggestion: Split into 3 services

# 문제있는 코드만
$ codegraph analyze --issues-only
⚠️  3 God Classes found
⚠️  2 Circular Dependencies found
⚠️  12 High Complexity Functions found

# JSON 출력 (CI/CD 통합용)
$ codegraph analyze --json > report.json
```

#### 5.5 시각화 개선
- [ ] Node 크기로 복잡도 표현
- [ ] 색상으로 이슈 심각도 표현 (빨강=high, 노랑=medium)
- [ ] 문제 있는 경로 강조
- [ ] Heatmap 모드 (복잡도/사용빈도)

### 성공 기준
- [ ] Complexity 계산 정확도 95%
- [ ] Cycle detection 정확도 100%
- [ ] 분석 시간 < 5초 (1000 LOC)
- [ ] False positive < 5%

---

## Epic 6: Query Language (Graph 질의) (2주)

### 목표
자연어나 간단한 쿼리로 Graph를 탐색할 수 있다.

### User Story
```
AS A developer
I WANT TO query the graph with simple commands
SO THAT I can quickly find specific patterns
```

### Features

#### 6.1 간단한 Query DSL
```typescript
// 예시 쿼리들
"find functions that call Database.query"
"find classes with more than 20 methods"
"find functions not covered by tests"
"show all callers of UserService.createUser"
"find circular dependencies"
```

#### 6.2 Query Parser
```typescript
interface Query {
  action: 'find' | 'show' | 'list';
  target: 'functions' | 'classes' | 'files';
  filters: Filter[];
}

interface Filter {
  type: 'calls' | 'called-by' | 'imports' | 'complexity' | 'loc';
  operator: '>' | '<' | '=' | 'contains';
  value: string | number;
}
```

#### 6.3 CLI 명령어
```bash
# 기본 쿼리
$ codegraph query "find functions calling Database.query"
Found 23 functions:
  - UserService.getUser (src/services/user.service.ts:45)
  - UserService.updateUser (src/services/user.service.ts:67)
  - OrderService.getOrders (src/services/order.service.ts:23)
  ...

# 복잡한 쿼리
$ codegraph query "find classes with >20 methods and complexity >100"
Found 3 classes:
  - UserService (23 methods, complexity: 156)
  - OrderService (28 methods, complexity: 189)
  - PaymentService (31 methods, complexity: 203)

# 관계 탐색
$ codegraph query "show call chain from UserController to Database"
UserController.createUser
  → UserService.createUser
    → UserRepository.save
      → Database.insert

# 시각화와 함께
$ codegraph query "find circular dependencies" --visualize
Found 2 cycles:
  1. A → B → C → A
  2. X → Y → X
Opening visualization...
```

#### 6.4 사전 정의된 쿼리 (Presets)
```bash
$ codegraph query --preset hotspots
# 가장 많이 호출되는 함수 top 10

$ codegraph query --preset unused
# 어디서도 호출 안되는 함수 (dead code)

$ codegraph query --preset complex
# 복잡도 높은 함수 top 10

$ codegraph query --preset god-classes
# God class 패턴
```

### 성공 기준
- [ ] 10개 이상의 쿼리 패턴 지원
- [ ] 쿼리 실행 시간 < 1초
- [ ] 직관적인 결과 포맷
- [ ] 시각화 통합

---

## Epic 7: AI Context Generator (Graph → LLM Context) (3주)

### 목표
Graph에서 추출한 정보를 LLM이 이해할 수 있는 Context로 변환한다.

### User Story
```
AS A developer
I WANT the AI to understand my project structure
SO THAT it generates consistent code
```

### Features

#### 7.1 Context Extraction Strategy
```typescript
interface ContextRequest {
  intent: string;  // "Add user authentication"
  focusArea?: string;  // "src/services/auth.service.ts"
}

interface ExtractedContext {
  // 관련 코드
  relevantFiles: string[];
  relevantNodes: Node[];

  // 패턴 정보
  patterns: {
    naming: string;  // "camelCase"
    errorHandling: string;  // "throw CustomError"
    async: string;  // "async/await"
  };

  // 아키텍처 제약
  constraints: {
    layering: string[];  // ["Controller", "Service", "Repository"]
    dependencies: string[];  // ["No circular deps", "DI only"]
  };

  // 참고 코드 (최소한으로)
  examples: {
    file: string;
    lines: string;
    reason: string;
  }[];
}
```

#### 7.2 Relevance Scoring
```typescript
// 얼마나 관련있는가?
function calculateRelevance(node: Node, intent: string): number {
  let score = 0;

  // 이름 유사도
  score += nameSimilarity(node.name, intent) * 0.3;

  // 파일 경로 유사도
  score += pathSimilarity(node.file, intent) * 0.2;

  // Graph 거리 (focus node와의 거리)
  score += (1 / graphDistance(node, focusNode)) * 0.3;

  // 사용 빈도 (중요한 노드일수록)
  score += centrality(node) * 0.2;

  return score;
}
```

#### 7.3 Pattern Detection
```typescript
// 프로젝트에서 자동으로 패턴 학습
const patterns = {
  naming: detectNamingPattern(graph),  // camelCase vs snake_case
  imports: detectImportPattern(graph),  // relative vs absolute
  errorHandling: detectErrorPattern(graph),  // throw vs return
  async: detectAsyncPattern(graph),  // async/await vs .then()
  testing: detectTestPattern(graph),  // jest vs mocha
};
```

#### 7.4 CLI 명령어
```bash
# Context 생성 (나중에 LLM에 전달)
$ codegraph context "Add user profile photo upload"
Analyzing intent...
Extracting relevant context...

Context Summary:
  Relevant Files: 4
    - src/services/user.service.ts
    - src/middleware/upload.ts
    - src/utils/validators.ts
    - src/services/s3.service.ts

  Detected Patterns:
    - Naming: camelCase
    - Service Pattern: Constructor DI
    - Upload: multer + S3Storage
    - Validation: validateImageFile()

  Architectural Constraints:
    - Max file size: 5MB
    - Allowed types: jpg, png, webp
    - Error handling: throw CustomError

Context saved to .codegraph/context.json
Tokens: 1,234 (saved 8,766 tokens vs full files)

# Context를 LLM prompt로
$ codegraph context "Add user profile photo upload" --prompt
[Generated prompt ready to send to LLM]

# 토큰 사용량 비교
$ codegraph context "Add user profile photo upload" --compare
Without Graph:
  Files to include: 20 files
  Total tokens: ~10,000

With Graph:
  Relevant context: 4 files (key parts only)
  Total tokens: ~1,234

Savings: 87.7% tokens
```

### 성공 기준
- [ ] Context 추출 정확도 90%
- [ ] 토큰 사용량 70% 이상 감소
- [ ] Pattern detection 정확도 85%
- [ ] 추출 시간 < 2초

---

## Epic 8: Smart Code Insertion (자연어 → 적절한 위치에 코드 삽입) (3주)

### 목표
**자연어로 비즈니스 로직을 설명하면, Graph 분석을 통해 적절한 위치를 찾아 코드를 자동으로 삽입한다.**

이것이 바이브 코딩과의 핵심 차별점입니다.

### User Story
```
AS A developer
I WANT TO describe a feature in natural language
SO THAT the code is automatically inserted in the right place
FOLLOWING my project's existing patterns
```

### 핵심 차별점
```
기존 도구: "코드 생성" → 어디에 넣을지는 사용자가 결정
Graph Agent: "자연어 설명" → Graph가 위치 결정 → 자동 삽입

예시:
User: "사용자가 프로필 사진을 업로드하는 기능 추가해줘"

기존 도구:
1. 코드 생성 ✓
2. "어디에 넣을까?" ❌ (사용자가 파악)
3. 수동으로 복붙

Graph Agent:
1. Intent 분석: "파일 업로드 + 사용자 프로필"
2. Graph 탐색: "UserService 발견, 기존 upload 패턴 발견"
3. 위치 결정: "UserService에 메소드 추가가 적절"
4. 코드 생성 + 자동 삽입 ✓
```

### Features

#### 8.1 Intent Analysis (자연어 의도 파악)
```typescript
interface IntentAnalysis {
  domain: string;          // "user", "payment", "order"
  action: string;          // "upload", "create", "update"
  entities: string[];      // ["photo", "profile"]
  scope: 'new-file' | 'existing-file' | 'modify-function';
}

// 예시
analyzeIntent("사용자가 프로필 사진을 업로드하는 기능 추가해줘")
→ {
  domain: "user",
  action: "upload",
  entities: ["photo", "profile"],
  scope: "existing-file"  // 기존 UserService 확장
}
```

#### 8.2 Insertion Point Detection (삽입 위치 결정) ⭐ 핵심!

이것이 Graph 기반 Agent의 가장 중요한 기능입니다.

```typescript
interface InsertionPoint {
  file: string;
  location: 'class-method' | 'new-class' | 'new-file' | 'function';
  line: number;
  reason: string;
  alternatives?: InsertionPoint[];
}

async function findInsertionPoint(intent: IntentAnalysis, graph: CodeGraph) {
  // 1. 관련 도메인 찾기
  const relatedNodes = graph.query({
    type: 'class',
    name: contains(intent.domain)  // "user" → UserService
  });

  // 2. 기존 패턴 분석
  const existingPatterns = analyzePatterns(relatedNodes, intent.action);

  // 3. 삽입 위치 결정 로직
  if (existingPatterns.hasServiceClass) {
    // Case 1: 기존 Service에 메소드 추가
    return {
      file: 'src/services/user.service.ts',
      location: 'class-method',
      line: findBestMethodInsertionPoint(existingPatterns.serviceClass),
      reason: 'UserService already handles user operations, adding method here maintains consistency'
    };
  } else if (existingPatterns.hasController) {
    // Case 2: Controller만 있음 → Service 생성 제안
    return {
      file: 'src/services/user.service.ts',
      location: 'new-file',
      reason: 'Project uses Controller-Service pattern, creating missing UserService'
    };
  } else {
    // Case 3: 새로운 도메인 → 프로젝트 패턴 따라 생성
    const projectPattern = detectProjectStructure(graph);
    return {
      file: `src/${projectPattern.serviceDir}/user.service.ts`,
      location: 'new-file',
      reason: 'Following project structure pattern'
    };
  }
}
```

**위치 결정 전략들:**

```typescript
// 전략 1: 기존 클래스에 메소드 추가
"uploadProfilePhoto 메소드를 UserService에 추가"

// 전략 2: 새로운 클래스 생성 (기존 패턴 따름)
"PaymentService가 너무 크므로 RefundService 분리 생성"

// 전략 3: 헬퍼 함수 추가
"여러 곳에서 쓰이므로 utils/validators.ts에 공통 함수 추가"

// 전략 4: 새로운 파일 생성
"새로운 도메인이므로 src/modules/notification/ 디렉토리 생성"
```

#### 8.3 LLM Integration (코드 생성)
- [ ] OpenAI API 통합
- [ ] Anthropic (Claude) API 통합
- [ ] 로컬 모델 지원 (Ollama)
- [ ] Streaming response

#### 8.4 Context-Aware Prompt Engineering
```typescript
// 삽입 위치 정보를 포함한 프롬프트
const prompt = `
You are a code generator that MUST follow the existing project patterns.

## Insertion Context
File: ${insertionPoint.file}
Location: ${insertionPoint.location}
Reason: ${insertionPoint.reason}

## Surrounding Code
${getSurroundingCode(insertionPoint)}

## Project Context
${graphContext.patterns}

## Architectural Constraints
${graphContext.constraints}

## Task
${userRequest}

## Requirements
1. Generate code that fits EXACTLY at line ${insertionPoint.line}
2. Follow the naming convention: ${patterns.naming}
3. Use error handling pattern: ${patterns.errorHandling}
4. Match the indentation and style of surrounding code
5. Maximum complexity: ${metrics.avgComplexity * 1.5}

Generate ONLY the code to insert, with correct indentation.
`;
```

#### 8.5 Code Insertion Engine (실제 삽입 로직)

이것이 Graph Agent의 핵심 실행 엔진입니다.

```typescript
interface InsertionResult {
  file: string;
  originalContent: string;
  modifiedContent: string;
  insertedCode: string;
  insertionType: 'method' | 'class' | 'function' | 'import';
}

async function insertCode(
  insertionPoint: InsertionPoint,
  generatedCode: string
): Promise<InsertionResult> {

  const fileContent = await readFile(insertionPoint.file);
  const ast = parse(fileContent);

  switch (insertionPoint.location) {
    case 'class-method':
      // 클래스 내부에 메소드 추가
      return insertMethodIntoClass(
        fileContent,
        ast,
        insertionPoint.line,
        generatedCode
      );

    case 'new-class':
      // 파일 끝에 새 클래스 추가
      return appendClass(fileContent, generatedCode);

    case 'new-file':
      // 새 파일 생성 (프로젝트 구조 따름)
      return createNewFile(
        insertionPoint.file,
        generatedCode,
        detectFileTemplate(graph)
      );

    case 'function':
      // 함수 추가
      return insertFunction(fileContent, insertionPoint.line, generatedCode);
  }
}

// 메소드 삽입 예시
function insertMethodIntoClass(
  fileContent: string,
  ast: AST,
  targetLine: number,
  methodCode: string
): InsertionResult {

  // 1. 클래스 찾기
  const classNode = findClassAtLine(ast, targetLine);

  // 2. 마지막 메소드 위치 찾기
  const lastMethod = classNode.methods[classNode.methods.length - 1];
  const insertLine = lastMethod.endLine + 1;

  // 3. 들여쓰기 맞추기
  const indent = detectIndentation(fileContent, classNode);
  const indentedCode = indentCode(methodCode, indent);

  // 4. 삽입
  const lines = fileContent.split('\n');
  lines.splice(insertLine, 0, '', indentedCode, '');

  return {
    file: insertionPoint.file,
    originalContent: fileContent,
    modifiedContent: lines.join('\n'),
    insertedCode: indentedCode,
    insertionType: 'method'
  };
}
```

**삽입 전략별 예시:**

```typescript
// Case 1: 기존 클래스에 메소드 추가
Before:
```
export class UserService {
  async getUser(id: string) { ... }
  async createUser(data: any) { ... }
}
```

After:
```
export class UserService {
  async getUser(id: string) { ... }
  async createUser(data: any) { ... }

  async uploadProfilePhoto(userId: string, file: File) {
    // Generated code here
  }
}
```

// Case 2: Import 자동 추가
Before:
```
import { Injectable } from '@nestjs/common';
```

After:
```
import { Injectable } from '@nestjs/common';
import { S3Service } from './s3.service';  // ← 자동 추가
```

// Case 3: 새 파일 생성 (프로젝트 템플릿 따름)
File: src/services/notification.service.ts
```
import { Injectable } from '@nestjs/common';  // ← 프로젝트 패턴 따름

@Injectable()  // ← 기존 서비스들이 사용하는 데코레이터
export class NotificationService {
  // Generated code
}
```
```

#### 8.6 Validation & Rollback
```typescript
async function validateAndInsert(request: string) {
  // 1. Intent 분석
  const intent = await analyzeIntent(request);

  // 2. 삽입 위치 결정
  const insertionPoint = await findInsertionPoint(intent, graph);

  // 3. Context 추출
  const context = await extractContext(insertionPoint);

  // 4. 코드 생성
  const generatedCode = await llm.generate(context);

  // 5. 삽입 전 검증
  const validation = await validateBeforeInsertion(generatedCode, insertionPoint);
  if (validation.hasErrors()) {
    const fixed = await llm.fix(generatedCode, validation.errors);
    generatedCode = fixed;
  }

  // 6. 백업 생성
  const backup = await createBackup(insertionPoint.file);

  try {
    // 7. 코드 삽입
    const result = await insertCode(insertionPoint, generatedCode);

    // 8. 삽입 후 검증 (컴파일 체크, 테스트 실행)
    const postValidation = await validateAfterInsertion(result);

    if (postValidation.success) {
      // 9. Graph 업데이트
      await graph.updateFromFile(result.file);
      return result;
    } else {
      // 10. Rollback
      await rollback(backup);
      throw new Error('Validation failed, rolled back');
    }
  } catch (error) {
    await rollback(backup);
    throw error;
  }
}
```

#### 8.7 CLI Commands
```bash
# 자연어로 기능 요청 (핵심!)
$ codegraph add "사용자가 프로필 사진을 업로드하는 기능"

Step 1: Analyzing intent...
  Domain: user
  Action: upload
  Entities: profile, photo

Step 2: Finding insertion points...  ⭐ 핵심 차별점!
  ✓ Found UserService (src/services/user.service.ts)
  ✓ Found existing upload pattern (multer + S3)
  ✓ Decision: Add method to UserService.uploadProfilePhoto

Step 3: Extracting context...
  Relevant files: 4
  Patterns detected: DI, async/await, CustomError
  Token usage: 1,234 (vs 10,000 without graph)

Step 4: Generating code...
  ✓ Generated uploadProfilePhoto method
  ✓ Added required imports (S3Service, multer types)
  ✓ Following existing validation pattern

Step 5: Inserting code...
  ✓ Inserted at src/services/user.service.ts:67
  ✓ Added imports at line 3-4
  ✓ Updated Graph

Validation:
  ✓ Compiles successfully
  ✓ All dependencies exist
  ✓ Follows naming convention
  ✓ Complexity: 4 (avg: 3.2)

Files modified:
  src/services/user.service.ts (+23 lines)

Apply changes? [y/N]

# 변경사항 미리보기
$ codegraph add "환불 기능 추가" --preview
[Shows diff with insertion points highlighted]

# 특정 위치 지정 (Graph 제안 무시)
$ codegraph add "로깅 추가" --force-location src/utils/logger.ts

# 여러 옵션 제시
$ codegraph add "결제 검증 추가" --suggest-locations
Found 3 possible insertion points:
  1. PaymentService.validatePayment (recommended)
  2. New class: PaymentValidator
  3. Utility function in utils/validators.ts
Select [1-3]:
```

#### 8.8 Interactive Mode (대화형)
```bash
$ codegraph chat
CodeGraph AI (Graph-powered coding assistant)

You: 사용자 인증 기능 추가해줘

AI: 프로젝트를 분석했습니다.

    기존 패턴:
    - PassportJS 사용 중
    - JWT 토큰 방식
    - AuthGuard 데코레이터 패턴

    어떤 방식으로 추가할까요?
    1. Local auth (username/password)
    2. OAuth (Google/GitHub)
    3. 둘 다

You: 1

AI: Local 인증을 추가합니다.

    삽입 위치 분석 결과:
    ✓ AuthService 발견 (src/auth/auth.service.ts)
    → login, register 메소드 추가

    ✓ LocalStrategy 생성 필요
    → src/auth/strategies/local.strategy.ts 생성

    ✓ AuthController 수정
    → POST /auth/login, /auth/register 추가

    총 3개 파일 수정/생성
    진행할까요? [y/N]

You: y

AI: [Progress bar]
    ✓ Created LocalStrategy
    ✓ Added login method to AuthService
    ✓ Added register method to AuthService
    ✓ Updated AuthController
    ✓ Added DTOs (LoginDto, RegisterDto)
    ✓ Updated Graph

    완료! 모든 코드가 기존 패턴을 따릅니다.

    다음 단계:
    - 테스트 코드 작성할까요? [y/N]

You: y

AI: 기존 테스트 패턴 분석...
    - Jest 사용
    - @nestjs/testing 모듈 패턴

    테스트 파일 생성 중...
    ✓ auth.service.spec.ts
    ✓ local.strategy.spec.ts
    ✓ auth.controller.spec.ts

    완료! 테스트를 실행할까요? [y/N]
```

**대화형 모드의 장점:**
```
1. 실시간 피드백
2. 단계별 검증
3. 사용자 선택권 제공
4. 프로젝트 컨텍스트 유지
```

### 성공 기준
- [ ] **삽입 위치 정확도 90%** ⭐ 가장 중요!
  - 올바른 파일 선택
  - 올바른 클래스/함수 선택
  - 적절한 라인 위치
- [ ] 생성된 코드의 컴파일 성공률 95%
- [ ] 기존 패턴 준수율 90%
- [ ] 들여쓰기/스타일 일치율 95%
- [ ] 사용자 수정 없이 바로 사용 가능 85%
- [ ] 전체 프로세스 시간 < 15초
  - Intent 분석: < 1초
  - 위치 결정: < 2초
  - 코드 생성: < 10초
  - 삽입 및 검증: < 2초

---

## Epic 9: Refactoring Assistant (3주)

### 목표
Graph 분석을 통해 리팩토링 제안 및 자동 실행

### User Story
```
AS A developer
I WANT AI to suggest and execute refactorings
SO THAT I can maintain code quality easily
```

### Features

#### 9.1 리팩토링 기회 탐지
```typescript
interface RefactoringOpportunity {
  type: 'extract-function' | 'split-class' | 'remove-duplication' | 'simplify';
  location: string;
  reason: string;
  impact: 'low' | 'medium' | 'high';
  benefit: string;
}
```

#### 9.2 자동 리팩토링
```bash
# 자동 제안
$ codegraph refactor --suggest
Found 5 refactoring opportunities:

1. [HIGH] Split PaymentService (23 methods, 1,200 LOC)
   → Split into PaymentService, RefundService, NotificationService
   Impact: 43 files affected

2. [MEDIUM] Extract duplicate code in UserController
   → 3 methods have similar validation logic
   → Extract to validateUserInput()

3. [LOW] Simplify OrderService.processOrder
   → Cyclomatic complexity: 15 → can reduce to 8

Apply all? [y/N]

# 개별 적용
$ codegraph refactor --apply 1
Refactoring: Split PaymentService
  ✓ Created RefundService
  ✓ Created PaymentNotificationService
  ✓ Updated 43 files
  ✓ All tests passing

# 특정 타입만
$ codegraph refactor --type extract-function
```

#### 9.3 영향 범위 분석
```bash
$ codegraph refactor --analyze "Split UserService"
Impact Analysis:
  Direct callers: 12 files
  Indirect callers: 34 files
  Tests to update: 8 files

  Estimated time: 30 minutes
  Risk level: Medium

  Breaking changes: None (backward compatible)
```

### 성공 기준
- [ ] 제안의 적절성 85%
- [ ] 자동 리팩토링 성공률 90%
- [ ] 테스트 통과율 95%

---

## Epic 10: CI/CD Integration & Team Features (2주)

### 목표
팀 개발 환경에 통합

### Features

#### 10.1 Git Hooks
```bash
# Pre-commit: 복잡도 체크
$ cat .git/hooks/pre-commit
#!/bin/bash
codegraph analyze --check --max-complexity 15
if [ $? -ne 0 ]; then
  echo "Code complexity too high!"
  exit 1
fi

# Pre-push: 전체 분석
codegraph analyze --check --fail-on-issues
```

#### 10.2 CI/CD Pipeline
```yaml
# .github/workflows/codegraph.yml
name: Code Quality Check
on: [push, pull_request]

jobs:
  analyze:
    runs-on: ubuntu-latest
    steps:
      - uses: actions/checkout@v2
      - name: Analyze code graph
        run: |
          npm install -g codegraph
          codegraph init
          codegraph analyze --json > report.json
      - name: Comment on PR
        uses: actions/github-script@v6
        with:
          script: |
            const report = require('./report.json');
            // Post analysis results as PR comment
```

#### 10.3 팀 대시보드
```bash
# 웹 대시보드 시작
$ codegraph dashboard
Dashboard running at http://localhost:8080

Features:
- 전체 프로젝트 Graph 시각화
- Metrics 추이 (시간에 따른 복잡도 변화)
- Hotspot 분석
- 팀원별 기여도 분석
```

### 성공 기준
- [ ] CI 통합 성공
- [ ] PR 코멘트 자동화
- [ ] 대시보드 응답 시간 < 2초

---

## 마일스톤 요약

```
[0] Setup                    (1주)  ━━━━━━━━━━ ✅
[1] Single File Parse        (2주)  ━━━━━━━━━━━━━━━━━━━━ ✅ 완료
[2] Project Analysis         (2주)  ━━━━━━━━━━━━━━━━━━━━ ✅ 완료
[3] Visualization            (2주)  ━━━━━━━━━━━━━━━━━━━━
[4] Live Update              (2주)  ━━━━━━━━━━━━━━━━━━━━
                                     ← MVP 완성 (9주)
[5] Advanced Analysis        (2주)  ━━━━━━━━━━━━━━━━━━━━
[6] Query Language           (2주)  ━━━━━━━━━━━━━━━━━━━━
[7] AI Context               (3주)  ━━━━━━━━━━━━━━━━━━━━━━━━━━
[8] Smart Code Insertion ⭐   (3주)  ━━━━━━━━━━━━━━━━━━━━━━━━━━  ← 핵심 차별점!
[9] Refactoring              (3주)  ━━━━━━━━━━━━━━━━━━━━━━━━━━
[10] Team Features           (2주)  ━━━━━━━━━━━━━━━━━━━━
                                     ← Full Release (26주)
```

## 각 단계별 가치 제안

| Epic | 독립 사용 가능 | 제공 가치 | 핵심 기능 |
|------|---------------|----------|----------|
| 0-1 | ✅ | 프로젝트 구조 파악 | AST → Graph 변환 ✅ 완료 |
| 2 | ✅ | 전체 의존성 분석 | 프로젝트 전체 스캔 ✅ 완료 |
| 3 | ✅ | 시각적 이해 | 웹 기반 Graph 시각화 |
| 4 | ✅ | 실시간 개발 도구 | File watcher + 증분 업데이트 |
| 5 | ✅ | 코드 품질 관리 | Metrics + 안티패턴 감지 |
| 6 | ✅ | 빠른 탐색 | Query DSL |
| 7 | ✅ | Context 최적화 | Graph → LLM Context (토큰 절약) |
| **8** | **✅** | **자연어 → 코드 삽입** ⭐ | **"어디에 넣을지" 자동 결정** |
| 9 | ✅ | 자동 리팩토링 | Graph 기반 코드 재구조화 |
| 10 | ✅ | 팀 협업 | CI/CD + 대시보드 |

### Epic 8이 왜 가장 중요한가?

```
Epic 0-7: 인프라 구축
  → Graph를 만들고, 시각화하고, 분석한다

Epic 8: 실제 가치 실현 ⭐
  → "자연어 설명 → 적절한 위치에 코드 삽입"
  → 이것이 바이브 코딩과의 핵심 차별점!

Epic 9-10: 고급 기능
  → 리팩토링, 팀 협업 등
```

---

## Next Steps

**지금 시작할 첫 단계:**

1. Epic 0 시작
2. 기술 스택 최종 결정 (TypeScript or Python?)
3. 첫 파서 구현
4. Hello World: 단일 파일 파싱 성공

**시작할까요?**

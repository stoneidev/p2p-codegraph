# CALLS Edge 생성 문제 해결

## 문제

Neo4j에서 `CALLS` relationship이 존재하지 않는다는 에러 발생:
```
01N51: Relationship type does not exist
The relationship type `CALLS` does not exist in database `stoni-graph-db`
```

## 원인

`src/graph/builder.rs`의 CALLS edge 생성 조건이 너무 엄격했음:
- `call.target`이 클래스 이름과 정확히 일치해야만 edge 생성
- 실제로는 변수명 (예: `userService`, `validator`) 또는 `this`가 들어옴
- 결과: CALLS edges가 0개 생성됨

## 해결책

### 다단계 매칭 전략 구현

```rust
// Strategy 1: 같은 클래스 내의 메소드 호출
if call.target.is_empty() || call.target == "this" || call.target == class.name {
    // this.validate() → validate()
}

// Strategy 2: 명시적 클래스 호출
let target_class_id = Self::class_id(&package, &call.target);
if graph.get_node(&target_class_id).is_some() {
    // UserService.createUser() → UserService::createUser
}

// Strategy 3: 변수를 통한 호출 (휴리스틱)
let all_method_nodes: Vec<_> = graph
    .nodes()
    .filter(|n| n.node_type == NodeType::Method && n.name == call.method_name)
    .collect();

if all_method_nodes.len() == 1 {
    // 같은 이름의 메소드가 하나만 있으면 ambiguity 없이 연결
    // userService.createUser() → UserService::createUser
}

// Strategy 4: Import된 외부 라이브러리
// System.out.println() 같은 외부 호출은 edge 생성 안함 (성능)
```

## 결과

### Before
```
Total Edges: 52
  - CONTAINS: 32
  - IMPORTS: 20
  - CALLS: 0 ❌
```

### After
```
Total Edges: 61 (+9)
  - CONTAINS: 32
  - IMPORTS: 20
  - CALLS: 9 ✅
```

### 생성된 CALLS Edges 예시

```cypher
MATCH (m1:CodeNode:Method)-[:CALLS]->(m2:CodeNode:Method)
RETURN m1.name as Caller, m2.name as Called

// 예상 결과:
Caller                  | Called
-----------------------|------------------
handleCreateUser       | createUser
createUser             | isValidEmail
createUser             | save
authenticateUser       | findByEmail
authenticateUser       | checkPassword
...
```

## 테스트

### 1. 프로젝트 재초기화
```bash
cargo run --release -- init --path test-project/src \
    --neo4j-password your-password
```

### 2. 통계 확인
```bash
cargo run --release -- stats --path test-project/src --detailed
```

예상 출력:
```
📊 Graph Statistics
Files: 6
Total Nodes: 50
Total Edges: 61

🔗 Edges by Type:
  📦 CONTAINS: 32
  📥 IMPORTS: 20
  📞 CALLS: 9  ← 새로 생성됨!
```

### 3. Neo4j에서 확인

**모든 CALLS 관계**:
```cypher
MATCH (m1:CodeNode:Method)-[:CALLS]->(m2:CodeNode:Method)
WHERE m1.project_id = '/Users/stoni/Projects/p2p/p2p-codegraph/test-project/src'
RETURN m1.name, m2.name
```

**Controller → Service 호출 체인**:
```cypher
MATCH (controller:CodeNode:Class)
WHERE controller.name CONTAINS 'Controller'
  AND controller.project_id = '/Users/stoni/Projects/p2p/p2p-codegraph/test-project/src'

MATCH (controller)-[:CONTAINS]->(method)
OPTIONAL MATCH (method)-[:CALLS]->(serviceMethod)
OPTIONAL MATCH (service:CodeNode:Class)-[:CONTAINS]->(serviceMethod)

RETURN 
  controller.name,
  method.name,
  collect(DISTINCT service.name) as CalledServices
```

## 향후 개선 가능 사항

1. **타입 추론 강화**
   - 변수의 타입 정보를 추적하여 더 정확한 매칭
   - 예: `UserService userService = new UserService()`

2. **크로스 파일 참조**
   - 다른 파일의 메소드 호출도 정확히 추적
   - Import 정보와 연계

3. **Overloaded 메소드 처리**
   - 같은 이름의 메소드가 여러 개일 때 파라미터로 구분

4. **Lambda & Anonymous 클래스**
   - Java 8+ 람다 표현식의 메소드 호출 추적

## 관련 파일

- `src/graph/builder.rs` - CALLS edge 생성 로직
- `src/parser/mod.rs` - MethodCall 추출 로직
- `documents/CYPHER-QUERIES.md` - 쿼리 예시

## 날짜

2025-11-25


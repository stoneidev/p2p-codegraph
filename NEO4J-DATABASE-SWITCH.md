# Neo4j 데이터베이스 전환 가이드

## 문제

Neo4j Browser에서 쿼리 실행 시 다음 에러 발생:
```
The label `CodeNode` does not exist in database `neo4j`
The relationship type `CONTAINS` does not exist in database `neo4j`
```

## 원인

- **데이터 저장 위치**: `stoni-graph-db` 데이터베이스
- **현재 조회 중인 데이터베이스**: `neo4j` (기본 DB)

→ 데이터베이스 불일치!

## 해결 방법

### 방법 1: Neo4j Browser에서 데이터베이스 전환 ⭐ 추천

#### 1단계: Neo4j Browser 접속
```
http://localhost:7474
```

#### 2단계: 좌측 상단의 데이터베이스 선택 드롭다운 클릭
- 현재: `neo4j` (기본)
- 변경: `stoni-graph-db` 선택

또는 쿼리 창에서:
```cypher
:use stoni-graph-db
```

#### 3단계: 데이터 확인
```cypher
MATCH (n:CodeNode)
RETURN count(n) as total
```

예상 결과: `total: 50`

### 방법 2: 쿼리에 데이터베이스 명시

Neo4j Browser 상단 드롭다운에서 `stoni-graph-db`를 선택하거나,

연결 문자열에 데이터베이스 명시:
```
bolt://localhost:7687/stoni-graph-db
```

### 방법 3: 기본 데이터베이스로 데이터 다시 저장

만약 항상 기본 `neo4j` 데이터베이스를 사용하고 싶다면:

```bash
cargo run --release -- init --path test-project/src \
    --neo4j-database neo4j \
    --neo4j-password 'Dsji0201!@'
```

**주의**: 이 방법은 데이터를 재생성합니다.

## 데이터베이스 확인 쿼리

### 현재 사용 중인 데이터베이스 확인
```cypher
CALL db.info()
```

### 모든 데이터베이스 목록 보기
```cypher
SHOW DATABASES
```

출력 예시:
```
name             | currentStatus | role      | requestedStatus
-----------------|---------------|-----------|----------------
neo4j            | online        | standalone| online
stoni-graph-db   | online        | standalone| online
system           | online        | standalone| online
```

### 특정 데이터베이스의 노드 개수 확인

**stoni-graph-db**:
```cypher
:use stoni-graph-db
MATCH (n) RETURN count(n)
// 예상: 50
```

**neo4j**:
```cypher
:use neo4j
MATCH (n) RETURN count(n)
// 예상: 0 (비어있음)
```

## 올바른 사용 절차

### 1. Neo4j Browser 접속
```
http://localhost:7474
```

### 2. 데이터베이스 전환
```cypher
:use stoni-graph-db
```

또는 좌측 상단 드롭다운에서 `stoni-graph-db` 선택

### 3. 데이터 확인
```cypher
MATCH (n:CodeNode)
RETURN labels(n) as Labels, count(n) as Count
ORDER BY Count DESC
```

예상 출력:
```
Labels                  | Count
------------------------|------
["CodeNode", "Method"]  | 32
["CodeNode", "Import"]  | 12
["CodeNode", "Class"]   | 6
```

### 4. 이제 모든 쿼리 실행 가능!

```cypher
// Controller 찾기
MATCH (controller:CodeNode:Class)
WHERE controller.name CONTAINS 'Controller'
  AND controller.project_id = '/Users/stoni/Projects/p2p/p2p-codegraph/test-project/src'
RETURN controller.name, controller.line

// 메소드 호출 관계
MATCH (m1:CodeNode:Method)-[:CALLS]->(m2:CodeNode:Method)
WHERE m1.project_id = '/Users/stoni/Projects/p2p/p2p-codegraph/test-project/src'
RETURN m1.name, m2.name
LIMIT 10

// Controller → Service 계층
MATCH (controller:CodeNode:Class)
WHERE controller.name CONTAINS 'Controller'
  AND controller.project_id = '/Users/stoni/Projects/p2p/p2p-codegraph/test-project/src'
MATCH (controller)-[:CONTAINS]->(method)
OPTIONAL MATCH (method)-[:CALLS]->(serviceMethod)
OPTIONAL MATCH (service:CodeNode:Class)-[:CONTAINS]->(serviceMethod)
RETURN controller.name, method.name, collect(DISTINCT service.name)
```

## 시각적 가이드

```
Neo4j Browser 상단:
┌─────────────────────────────────────────────────┐
│ [Database: neo4j ▼]  [새 쿼리] [저장] [설정]     │  ← 여기 클릭!
└─────────────────────────────────────────────────┘
         ↓
┌─────────────────────┐
│ ○ neo4j            │  ← 현재 선택 (비어있음)
│ ● stoni-graph-db   │  ← 이것으로 변경! (데이터 있음)
│ ○ system           │
└─────────────────────┘
```

## 왜 별도 데이터베이스를 사용하나?

1. **데이터 격리**: 여러 프로젝트를 분리해서 관리
2. **안전성**: 기본 `neo4j` DB를 보호
3. **명확성**: 프로젝트 전용 DB로 명확한 관리

## 트러블슈팅

### Q: 데이터베이스 목록에 `stoni-graph-db`가 없어요
**A**: 데이터베이스 생성이 안됐을 수 있습니다.

```cypher
CREATE DATABASE `stoni-graph-db` IF NOT EXISTS
```

그 다음 데이터 다시 저장:
```bash
cargo run -- init --path test-project/src --neo4j-password 'Dsji0201!@'
```

### Q: `:use` 명령어가 작동하지 않아요
**A**: Neo4j 버전에 따라 다릅니다.

- **Neo4j 4.0+**: `:use stoni-graph-db` 사용 가능
- **Neo4j 3.x**: 드롭다운 메뉴에서만 전환 가능

### Q: 데이터베이스를 전환했는데도 데이터가 안 보여요
**A**: 프로젝트를 다시 초기화하세요:

```bash
cargo run -- init --path test-project/src \
    --neo4j-database stoni-graph-db \
    --neo4j-password 'Dsji0201!@'
```

## 빠른 체크리스트

- [ ] Neo4j Browser 접속 (http://localhost:7474)
- [ ] 좌측 상단에서 데이터베이스 확인
- [ ] `stoni-graph-db` 선택 또는 `:use stoni-graph-db` 실행
- [ ] `MATCH (n:CodeNode) RETURN count(n)` 실행
- [ ] 결과가 `50`이면 성공! ✅

## 참고

- 데이터는 `/Users/stoni/Projects/p2p/p2p-codegraph/.env`에 설정된 DB에 저장됩니다
- `NEO4J_DATABASE=stoni-graph-db`가 기본값입니다
- 다른 DB로 변경하려면 `.env` 파일 수정 또는 `--neo4j-database` 플래그 사용


# 🔍 CALLS 관계 검증 가이드

## 현재 상황
- Total Nodes: **50**
- Total Edges: **61**
- **CALLS edges: 9** ✅

CALLS 관계는 존재하지만, `UserController.create -> UserService.createUser` 경로가 쿼리에서 보이지 않습니다.

---

## 🎯 단계별 검증 쿼리

Neo4j Browser에서 **`:use stoni-graph-db`** 실행 후 아래 쿼리들을 순서대로 실행하세요.

### 1️⃣ 모든 CALLS 관계 확인

```cypher
MATCH (m1:CodeNode:Method)-[r:CALLS]->(m2)
WHERE m1.project_id = '/Users/stoni/Projects/p2p/p2p-codegraph/test-project/src'
RETURN m1.name as Caller, m2.name as Callee
ORDER BY m1.name;
```

**예상 결과**: 9개의 CALLS 관계가 나와야 합니다.

---

### 2️⃣ UserController 클래스 확인

```cypher
MATCH (n:CodeNode:Class {name: 'UserController'})
WHERE n.project_id = '/Users/stoni/Projects/p2p/p2p-codegraph/test-project/src'
RETURN n;
```

**확인사항**: 
- 노드가 존재하는가?
- `file_path`, `name` 속성이 올바른가?

---

### 3️⃣ UserController의 모든 메소드

```cypher
MATCH (controller:CodeNode:Class {name: 'UserController'})
  -[:CONTAINS]->(method:CodeNode:Method)
WHERE controller.project_id = '/Users/stoni/Projects/p2p/p2p-codegraph/test-project/src'
RETURN 
  method.name as MethodName, 
  method.line as Line, 
  method.signature as Signature
ORDER BY method.line;
```

**예상 결과**:
- `create` (line 14)
- `get` (line 23)
- `list` (line 32)
- `update` (line 36)
- `delete` (line 45)

---

### 4️⃣ create 메소드 상세 정보

```cypher
MATCH (m:CodeNode:Method {name: 'create'})
WHERE m.project_id = '/Users/stoni/Projects/p2p/p2p-codegraph/test-project/src'
RETURN m.name, m.line, m.signature, m.file_path, labels(m);
```

**확인사항**:
- 메소드가 존재하는가?
- `line: 14`가 맞는가?

---

### 5️⃣ create 메소드에서 나가는 모든 관계

```cypher
MATCH (m:CodeNode:Method {name: 'create'})-[r]->(target)
WHERE m.project_id = '/Users/stoni/Projects/p2p/p2p-codegraph/test-project/src'
RETURN 
  type(r) as RelationType, 
  labels(target) as TargetLabels, 
  target.name as TargetName;
```

**예상 결과**:
- `CALLS` 관계가 있어야 함!

만약 **결과가 없다면** → `create` 메소드의 CALLS가 생성되지 않은 것!

---

### 6️⃣ UserService 클래스와 메소드들

```cypher
MATCH (service:CodeNode:Class {name: 'UserService'})
  -[:CONTAINS]->(method:CodeNode:Method)
WHERE service.project_id = '/Users/stoni/Projects/p2p/p2p-codegraph/test-project/src'
RETURN 
  service.name as ClassName,
  method.name as MethodName, 
  method.line as Line
ORDER BY method.line;
```

**예상 결과**:
- `createUser` 메소드가 있어야 함

---

### 7️⃣ createUser 메소드로 들어오는 모든 CALLS

```cypher
MATCH (caller)-[r:CALLS]->(m:CodeNode:Method {name: 'createUser'})
WHERE m.project_id = '/Users/stoni/Projects/p2p/p2p-codegraph/test-project/src'
RETURN 
  caller.name as CallerMethod, 
  type(r) as RelationType, 
  m.name as TargetMethod;
```

**예상 결과**:
- `create` -> `createUser` CALLS가 있어야 함!

만약 **결과가 없다면** → CALLS 엣지가 생성되지 않은 것!

---

### 8️⃣ 전체 경로 확인 (문제의 쿼리)

```cypher
MATCH path = (controller:CodeNode:Class {name: 'UserController'})
  -[:CONTAINS]->(createMethod:CodeNode:Method {name: 'create'})
  -[:CALLS]->(createUserMethod:CodeNode:Method {name: 'createUser'})
  <-[:CONTAINS]-(service:CodeNode:Class {name: 'UserService'})
WHERE controller.project_id = '/Users/stoni/Projects/p2p/p2p-codegraph/test-project/src'
RETURN path;
```

**예상 결과**: 완전한 경로가 나와야 함!

---

## 🔧 문제 진단

### Case A: 5번 쿼리에서 결과가 없는 경우
**원인**: `create` 메소드의 CALLS 엣지가 생성되지 않음

**해결**:
1. Parser가 메소드 호출을 추출하는지 확인
2. GraphBuilder가 CALLS 엣지를 생성하는지 확인
3. 재import 필요

### Case B: 5번에서 결과가 있지만 `createUser`가 아닌 경우
**원인**: CALLS 타겟이 잘못 매칭됨

**해결**:
- GraphBuilder의 메소드 호출 매칭 로직 수정

### Case C: 7번 쿼리에서 결과가 없는 경우
**원인**: `createUser` 메소드가 Neo4j에 없거나, CALLS가 이 메소드를 타겟으로 하지 않음

**해결**:
- UserService.java 파싱 확인
- 메소드 ID 생성 로직 확인

---

## 📊 대안 쿼리 (더 관대한 매칭)

### 방법 1: 클래스 제약 없이 검색

```cypher
MATCH (m1:CodeNode:Method {name: 'create'})-[:CALLS]->(m2:CodeNode:Method)
WHERE m1.project_id = '/Users/stoni/Projects/p2p/p2p-codegraph/test-project/src'
RETURN m1.name, m2.name;
```

### 방법 2: 모든 UserController 메소드의 CALLS

```cypher
MATCH (controller:CodeNode:Class {name: 'UserController'})
  -[:CONTAINS]->(method:CodeNode:Method)
  -[:CALLS]->(target)
WHERE controller.project_id = '/Users/stoni/Projects/p2p/p2p-codegraph/test-project/src'
RETURN 
  method.name as ControllerMethod,
  target.name as CalledMethod
ORDER BY method.name;
```

### 방법 3: 이름 패턴 매칭

```cypher
MATCH (m1:CodeNode:Method)-[:CALLS]->(m2:CodeNode:Method)
WHERE m1.project_id = '/Users/stoni/Projects/p2p/p2p-codegraph/test-project/src'
  AND m1.name = 'create'
  AND m2.name CONTAINS 'create'
RETURN m1.name, m2.name;
```

---

## 🚀 다음 단계

1. **위 쿼리들을 순서대로 실행**
2. **어느 단계에서 결과가 없는지 확인**
3. **결과를 공유해주시면 정확한 원인 파악 가능**

---

## 💡 빠른 재import 명령어

만약 데이터에 문제가 있다면:

```bash
cd /Users/stoni/Projects/p2p/p2p-codegraph

# 1. 기존 데이터 삭제 및 재import
/Users/stoni/.cargo/bin/cargo run -- init test-project/src

# 2. 결과 확인
/Users/stoni/.cargo/bin/cargo run -- stats --path test-project/src
```

그 후 다시 쿼리 테스트!


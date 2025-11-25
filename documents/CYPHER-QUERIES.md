# Neo4j Cypher Queries for Layered Architecture

## 레이어드 아키텍처 분석 쿼리

### 1. Controller 레이어 시작 - 전체 의존성 탐색

```cypher
// Controller에서 시작하여 모든 의존성을 탐색 (깊이 제한 없음)
MATCH path = (controller:CodeNode:Class)
  -[:CONTAINS|CALLS|IMPORTS*1..10]->(dependency)
WHERE controller.name CONTAINS 'Controller'
  AND controller.project_id = '/Users/stoni/Projects/p2p/p2p-codegraph/test-project/src'
RETURN path
LIMIT 100
```

### 2. Controller → Service → Model 계층 구조

```cypher
// 레이어드 아키텍처의 전형적인 흐름
MATCH (controller:CodeNode:Class)
WHERE controller.name CONTAINS 'Controller'
  AND controller.project_id = '/Users/stoni/Projects/p2p/p2p-codegraph/test-project/src'

// Controller가 포함하는 메소드들
OPTIONAL MATCH (controller)-[:CONTAINS]->(controllerMethod:CodeNode:Method)

// Controller 메소드가 호출하는 Service 메소드들
OPTIONAL MATCH (controllerMethod)-[:CALLS]->(serviceMethod:CodeNode:Method)

// Service 메소드가 속한 Service 클래스
OPTIONAL MATCH (service:CodeNode:Class)-[:CONTAINS]->(serviceMethod)
WHERE service.name CONTAINS 'Service'

// Service 메소드가 호출하는 Model 관련 메소드들
OPTIONAL MATCH (serviceMethod)-[:CALLS]->(modelMethod:CodeNode:Method)

// Model 메소드가 속한 Model 클래스
OPTIONAL MATCH (model:CodeNode:Class)-[:CONTAINS]->(modelMethod)
WHERE model.name IN ['User', 'Admin', 'Order', 'Product']

RETURN 
  controller.name as Controller,
  collect(DISTINCT service.name) as Services,
  collect(DISTINCT model.name) as Models
```

### 3. Controller별 의존성 트리 (계층별)

```cypher
// UserController의 전체 의존성 트리
MATCH (controller:CodeNode:Class {name: 'UserController'})
WHERE controller.project_id = '/Users/stoni/Projects/p2p/p2p-codegraph/test-project/src'

// Layer 1: Controller 메소드들
MATCH (controller)-[:CONTAINS]->(method1:CodeNode:Method)

// Layer 2: Service 호출
OPTIONAL MATCH (method1)-[:CALLS]->(serviceMethod:CodeNode:Method)
OPTIONAL MATCH (service:CodeNode:Class)-[:CONTAINS]->(serviceMethod)

// Layer 3: Service가 사용하는 Import (외부 라이브러리/Model)
OPTIONAL MATCH (service)-[:IMPORTS]->(import:CodeNode:Import)

// Layer 4: Service 메소드가 호출하는 Utility/Model 메소드
OPTIONAL MATCH (serviceMethod)-[:CALLS]->(utilMethod:CodeNode:Method)
OPTIONAL MATCH (util:CodeNode:Class)-[:CONTAINS]->(utilMethod)

RETURN 
  controller.name as Layer0_Controller,
  collect(DISTINCT method1.name) as Layer1_ControllerMethods,
  collect(DISTINCT service.name) as Layer2_Services,
  collect(DISTINCT import.name) as Layer3_Dependencies,
  collect(DISTINCT util.name) as Layer4_Utilities
```

### 4. 역방향 의존성 분석 (누가 이 Controller를 사용하는가)

```cypher
// UserController를 의존하는 모든 컴포넌트
MATCH (controller:CodeNode:Class {name: 'UserController'})
WHERE controller.project_id = '/Users/stoni/Projects/p2p/p2p-codegraph/test-project/src'

// 역방향으로 탐색
MATCH path = (other)-[*1..5]->(controller)
WHERE other <> controller

RETURN path
LIMIT 50
```

### 5. 레이어 위반 감지 (Controller가 Model/Repository를 직접 사용하는지)

```cypher
// Anti-pattern: Controller가 Service를 건너뛰고 직접 Model/Repository 접근
MATCH (controller:CodeNode:Class)
WHERE controller.name CONTAINS 'Controller'
  AND controller.project_id = '/Users/stoni/Projects/p2p/p2p-codegraph/test-project/src'

MATCH (controller)-[:CONTAINS]->(method:CodeNode:Method)

// Controller 메소드가 직접 Model 메소드를 호출하는지 확인
MATCH (method)-[:CALLS]->(modelMethod:CodeNode:Method)
MATCH (model:CodeNode:Class)-[:CONTAINS]->(modelMethod)
WHERE model.name IN ['User', 'Admin', 'Order', 'Product']

// Service를 거치지 않는 경우
WHERE NOT EXISTS {
  MATCH (method)-[:CALLS]->(serviceMethod:CodeNode:Method)
  MATCH (service:CodeNode:Class)-[:CONTAINS]->(serviceMethod)
  WHERE service.name CONTAINS 'Service'
  AND (serviceMethod)-[:CALLS*1..3]->()-[:CONTAINS*0..1]->(model)
}

RETURN 
  controller.name as Controller,
  method.name as Method,
  model.name as DirectModelAccess,
  'LAYER_VIOLATION' as Issue
```

### 6. 복잡도 분석 (Controller별 의존성 개수)

```cypher
// 각 Controller가 의존하는 Service/Model의 개수
MATCH (controller:CodeNode:Class)
WHERE controller.name CONTAINS 'Controller'
  AND controller.project_id = '/Users/stoni/Projects/p2p/p2p-codegraph/test-project/src'

// Service 의존성
OPTIONAL MATCH (controller)-[:CONTAINS]->()-[:CALLS]->()
  <-[:CONTAINS]-(service:CodeNode:Class)
WHERE service.name CONTAINS 'Service'

// Import 의존성
OPTIONAL MATCH (controller)-[:IMPORTS]->(import:CodeNode:Import)

RETURN 
  controller.name as Controller,
  controller.line as Line,
  count(DISTINCT service) as ServiceDependencies,
  count(DISTINCT import) as ImportDependencies,
  count(DISTINCT service) + count(DISTINCT import) as TotalDependencies
ORDER BY TotalDependencies DESC
```

### 7. 특정 엔드포인트의 전체 호출 체인

```cypher
// handleCreateUser 메소드의 전체 실행 경로
MATCH (controller:CodeNode:Class)
WHERE controller.name = 'UserController'
  AND controller.project_id = '/Users/stoni/Projects/p2p/p2p-codegraph/test-project/src'

MATCH (controller)-[:CONTAINS]->(method:CodeNode:Method)
WHERE method.name = 'handleCreateUser'

// 이 메소드가 호출하는 모든 것들 (재귀적으로 최대 5단계)
MATCH path = (method)-[:CALLS*1..5]->(called)

RETURN path
```

### 8. 레이어별 노드 그룹화

```cypher
// 프로젝트의 모든 클래스를 레이어별로 분류
MATCH (class:CodeNode:Class)
WHERE class.project_id = '/Users/stoni/Projects/p2p/p2p-codegraph/test-project/src'

RETURN 
  CASE
    WHEN class.name CONTAINS 'Controller' THEN 'Presentation'
    WHEN class.name CONTAINS 'Service' THEN 'Business'
    WHEN class.name IN ['User', 'Admin', 'Order', 'Product'] THEN 'Domain'
    WHEN class.name CONTAINS 'Repository' OR class.name CONTAINS 'DAO' THEN 'DataAccess'
    WHEN class.name CONTAINS 'Validator' OR class.name CONTAINS 'Util' THEN 'Utility'
    ELSE 'Other'
  END as Layer,
  collect(class.name) as Classes,
  count(class) as ClassCount
ORDER BY Layer
```

### 9. Cross-cutting Concerns 분석 (Utility/Helper 사용)

```cypher
// 여러 레이어에서 공통으로 사용되는 Utility 찾기
MATCH (utility:CodeNode:Class)
WHERE utility.name CONTAINS 'Validator' 
   OR utility.name CONTAINS 'Util'
   OR utility.name CONTAINS 'Helper'
   AND utility.project_id = '/Users/stoni/Projects/p2p/p2p-codegraph/test-project/src'

// 이 Utility를 사용하는 모든 클래스
MATCH (user:CodeNode:Class)-[:CONTAINS]->()-[:CALLS]->()<-[:CONTAINS]-(utility)

RETURN 
  utility.name as Utility,
  collect(DISTINCT user.name) as UsedBy,
  count(DISTINCT user) as UsageCount
ORDER BY UsageCount DESC
```

### 10. 시각화를 위한 전체 그래프 (Controller 중심)

```cypher
// Neo4j Browser에서 시각화하기 좋은 쿼리
MATCH (controller:CodeNode:Class)
WHERE controller.name CONTAINS 'Controller'
  AND controller.project_id = '/Users/stoni/Projects/p2p/p2p-codegraph/test-project/src'

// Controller와 연결된 모든 노드 (2단계까지)
MATCH path = (controller)-[*1..2]-(related)

RETURN path
LIMIT 200
```

## 실행 방법

### Neo4j Browser에서 실행

1. Neo4j Browser 접속: http://localhost:7474
2. 로그인 (neo4j / your-password)
3. 위 쿼리 복사 & 붙여넣기
4. 실행 (Ctrl+Enter 또는 실행 버튼)

### 주의사항

- `project_id`는 실제 프로젝트 경로로 변경하세요
- 큰 프로젝트의 경우 `LIMIT`을 조정하세요
- `*1..10`은 재귀 깊이를 의미합니다 (성능 주의)

### ✅ CALLS Edge 생성 확인

현재 test-project에서 **9개의 CALLS edges**가 생성되었습니다!

**간단한 확인 쿼리**:
```cypher
MATCH (m1:CodeNode:Method)-[:CALLS]->(m2:CodeNode:Method)
WHERE m1.project_id = '/Users/stoni/Projects/p2p/p2p-codegraph/test-project/src'
RETURN m1.name as Caller, m2.name as Called
LIMIT 20
```

예상 결과: 9개의 메소드 호출 관계가 표시됩니다.

## 결과 예시

**Controller → Service → Model 계층 구조 쿼리 결과**:

| Controller | Services | Models |
|------------|----------|--------|
| UserController | [UserService, AuthService] | [User, Admin] |
| OrderController | [OrderService, PaymentService] | [Order, Payment] |

**레이어 위반 감지 결과**:

| Controller | Method | DirectModelAccess | Issue |
|------------|--------|-------------------|-------|
| OrderController | createOrder | Order | LAYER_VIOLATION |

이는 OrderController가 Service를 거치지 않고 직접 Order 모델에 접근하는 것을 의미합니다.

## 성능 최적화 팁

1. **인덱스 생성**:
```cypher
CREATE INDEX node_name IF NOT EXISTS FOR (n:CodeNode) ON (n.name)
CREATE INDEX node_type IF NOT EXISTS FOR (n:CodeNode) ON (n.node_type)
CREATE INDEX project_id IF NOT EXISTS FOR (n:CodeNode) ON (n.project_id)
```

2. **재귀 깊이 제한**: `*1..5` 대신 `*1..3`으로 줄이기
3. **LIMIT 사용**: 항상 `LIMIT`을 추가하여 결과 크기 제한
4. **EXPLAIN/PROFILE 사용**: 쿼리 성능 분석
```cypher
PROFILE
MATCH (controller:CodeNode:Class)
WHERE controller.name CONTAINS 'Controller'
RETURN count(controller)
```

## 추가 분석 쿼리

### Circular Dependency 감지

```cypher
// Service 간 순환 의존성 찾기
MATCH (service1:CodeNode:Class)-[:CONTAINS]->()-[:CALLS*1..5]->()
  <-[:CONTAINS]-(service2:CodeNode:Class)
WHERE service1.name CONTAINS 'Service'
  AND service2.name CONTAINS 'Service'
  AND service1 <> service2

MATCH (service2)-[:CONTAINS]->()-[:CALLS*1..5]->()<-[:CONTAINS]-(service1)

RETURN 
  service1.name as Service1,
  service2.name as Service2,
  'CIRCULAR_DEPENDENCY' as Issue
```

### God Class 감지 (너무 많은 의존성)

```cypher
// 10개 이상의 다른 클래스를 사용하는 클래스 찾기
MATCH (class:CodeNode:Class)-[:CONTAINS]->()-[:CALLS]->()
  <-[:CONTAINS]-(dependency:CodeNode:Class)
WHERE class.project_id = '/Users/stoni/Projects/p2p/p2p-codegraph/test-project/src'
  AND class <> dependency

WITH class, count(DISTINCT dependency) as depCount
WHERE depCount >= 10

RETURN 
  class.name as PossibleGodClass,
  depCount as DependencyCount
ORDER BY depCount DESC
```


# 🔧 크로스 패키지 CALLS 엣지 생성 문제 해결

## 📋 문제 요약

**문제:** UserController의 `create` 메소드에서 UserService의 `createUser` 메소드를 호출하는 CALLS 엣지가 생성되지 않음

**쿼리:**
```cypher
MATCH path = (controller:CodeNode:Class {name: 'UserController'})
  -[:CONTAINS]->(method:CodeNode:Method)
  -[:CALLS]->(serviceMethod:CodeNode:Method)
  <-[:CONTAINS]-(service:CodeNode:Class {name: 'UserService'})
WHERE controller.project_id = '/Users/stoni/Projects/p2p/p2p-codegraph/examples/test-project/com'
RETURN path
```

**결과:** "No changes, no records"

---

## 🔍 원인 분석

### 1. Parser는 정상 동작

Parser가 메소드 호출을 올바르게 추출:

```json
{
  "name": "create",
  "calls": [
    {
      "target": "userService",
      "method_name": "createUser",
      "line": 16
    }
  ]
}
```

### 2. GraphBuilder 매칭 로직의 한계

**기존 Strategy 3 코드:**

```rust
// Strategy 3: 변수명을 클래스명으로 변환 (camelCase -> PascalCase)
let potential_class_name = Self::variable_to_class_name(&call.target);
let potential_class_id = Self::class_id(&package, &potential_class_name);
//                                       ^^^^^^^^
//                                       현재 클래스의 패키지 사용 ❌
```

**문제점:**
- `UserController`의 패키지: `com.example.controllers`
- `UserService`의 패키지: `com.example.services`
- GraphBuilder가 `com.example.controllers::UserService`를 찾으려 함
- 하지만 실제로는 `com.example.services::UserService`에 있음
- **결과:** 매칭 실패, CALLS 엣지 생성 안 됨

### 3. Import 정보 미활용

UserController.java에는 이미 정보가 있음:

```java
import com.example.services.UserService;  // ← 이 정보를 활용 안 함!
```

---

## ✅ 해결 방법

### Strategy 3 업그레이드: Import 기반 패키지 해석

**새로운 로직:**

```rust
// Strategy 3: 변수명을 클래스명으로 변환 + Import 활용
let potential_class_name = Self::variable_to_class_name(&call.target);

// 3a: 같은 패키지에서 먼저 찾기
let potential_class_id = Self::class_id(&package, &potential_class_name);
if graph.get_node(&potential_class_id).is_some() {
    let target_method_id = Self::method_id(&potential_class_id, &call.method_name);
    if graph.get_node(&target_method_id).is_some() {
        graph.add_edge(Edge {
            from: method_id.clone(),
            to: target_method_id,
            edge_type: EdgeType::Calls,
        });
        continue;
    }
}

// 3b: Import 목록에서 해당 클래스 찾기
// com.example.services.UserService import가 있으면, UserService 클래스 찾기
let mut found_via_import = false;
for import in &parsed.imports {
    if import.path.ends_with(&potential_class_name) {
        // import의 전체 경로로 class_id 생성
        // com.example.services.UserService -> package: com.example.services
        let import_parts: Vec<&str> = import.path.rsplitn(2, '.').collect();
        if import_parts.len() == 2 {
            let imported_package = Some(import_parts[1].to_string());
            let imported_class_id = Self::class_id(&imported_package, &potential_class_name);
            
            if graph.get_node(&imported_class_id).is_some() {
                let target_method_id = Self::method_id(&imported_class_id, &call.method_name);
                if graph.get_node(&target_method_id).is_some() {
                    graph.add_edge(Edge {
                        from: method_id.clone(),
                        to: target_method_id,
                        edge_type: EdgeType::Calls,
                    });
                    found_via_import = true;
                    break;
                }
            }
        }
    }
}

if found_via_import {
    continue;
}
```

---

## 📊 결과

### Before (수정 전)
```
Total Edges: 93
Edges: Calls: 8, Imports: 45, Contains: 40
```

### After (수정 후)
```
Total Edges: 105
Edges: Calls: 19, Imports: 38, Contains: 48
```

**개선:**
- CALLS 엣지: **8 → 19** (+11개, +137% 증가!)
- 크로스 패키지 호출 매칭 성공 ✅

---

## 🎯 검증

### 검증 쿼리 1: create 메소드의 CALLS

```cypher
MATCH (m:CodeNode:Method {name: 'create'})-[r:CALLS]->(target)
WHERE m.project_id = '/Users/stoni/Projects/p2p/p2p-codegraph/examples/test-project/com'
RETURN m.name as Caller, target.name as Callee;
```

**결과:**
```
Caller  | Callee
--------|------------
create  | createUser
```

✅ **성공!**

### 검증 쿼리 2: 전체 경로 시각화

```cypher
MATCH path = (controller:CodeNode:Class {name: 'UserController'})
  -[:CONTAINS]->(createMethod:CodeNode:Method {name: 'create'})
  -[:CALLS]->(createUserMethod:CodeNode:Method {name: 'createUser'})
  <-[:CONTAINS]-(service:CodeNode:Class {name: 'UserService'})
WHERE controller.project_id = '/Users/stoni/Projects/p2p/p2p-codegraph/examples/test-project/com'
RETURN path;
```

**결과:** 완전한 경로 그래프 시각화!

```
UserController -[:CONTAINS]-> create -[:CALLS]-> createUser <-[:CONTAINS]- UserService
```

✅ **성공!**

---

## 🔑 핵심 인사이트

1. **Import 문은 타입 정보의 보고다**
   - 변수의 타입을 추론할 수 있는 가장 명확한 힌트
   - 패키지 간 의존성을 명시적으로 보여줌

2. **단계적 매칭 전략이 중요하다**
   - 같은 패키지 우선 → Import 기반 → 전역 검색
   - 각 단계에서 실패하면 다음 단계로

3. **실제 프로젝트는 다층 구조다**
   - 레이어드 아키텍처: Controller → Service → Repository
   - 각 레이어가 다른 패키지에 있음
   - 크로스 패키지 매칭이 필수!

---

## 📈 확장 가능성

### 향후 개선 방향

1. **필드 타입 추론**
   ```java
   private UserService userService;  // ← 필드 선언의 타입 정보
   ```

2. **생성자 파라미터 추적**
   ```java
   public UserController(UserService userService) {
       this.userService = userService;  // ← DI 패턴
   }
   ```

3. **제네릭 타입 해석**
   ```java
   List<User> users = userService.getAllUsers();
   ```

4. **static import 처리**
   ```java
   import static com.example.Utils.*;
   ```

---

## 📝 관련 문서

- **CALLS-EDGE-FIX.md**: 초기 CALLS 엣지 생성 문제 해결
- **FINAL-TEST-QUERIES.md**: 최종 테스트 쿼리 모음
- **documents/CYPHER-QUERIES.md**: 레이어드 아키텍처 분석 가이드

---

## ✅ 체크리스트

- [x] Parser가 메소드 호출 추출하는지 확인
- [x] GraphBuilder Strategy 3에 Import 매칭 로직 추가
- [x] 빌드 및 컴파일 성공
- [x] 테스트 프로젝트 재import
- [x] CALLS 엣지 개수 증가 확인 (8 → 19)
- [x] create → createUser CALLS 생성 검증
- [x] Neo4j 쿼리로 시각화 확인
- [x] 문서화 완료

---

**작성일:** 2025-11-25  
**상태:** ✅ 완료  
**영향:** GraphBuilder (src/graph/builder.rs)


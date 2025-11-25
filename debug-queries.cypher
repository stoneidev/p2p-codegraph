// ============================================
// 🔍 Neo4j 데이터 디버깅 쿼리
// ============================================

// 1. 전체 노드 개수 확인
MATCH (n)
WHERE n.project_id = '/Users/stoni/Projects/p2p/p2p-codegraph/test-project/src'
RETURN count(n) as TotalNodes;

// 2. 노드 타입별 개수
MATCH (n:CodeNode)
WHERE n.project_id = '/Users/stoni/Projects/p2p/p2p-codegraph/test-project/src'
RETURN labels(n) as Labels, count(n) as Count
ORDER BY Count DESC;

// 3. UserController 노드 확인
MATCH (n:CodeNode)
WHERE n.name = 'UserController' 
  AND n.project_id = '/Users/stoni/Projects/p2p/p2p-codegraph/test-project/src'
RETURN n;

// 4. UserController의 메소드들
MATCH (controller:CodeNode:Class {name: 'UserController'})
  -[:CONTAINS]->(method:CodeNode:Method)
WHERE controller.project_id = '/Users/stoni/Projects/p2p/p2p-codegraph/test-project/src'
RETURN controller.name, method.name, method.line
ORDER BY method.line;

// 5. UserService 노드 확인
MATCH (n:CodeNode)
WHERE n.name = 'UserService'
  AND n.project_id = '/Users/stoni/Projects/p2p/p2p-codegraph/test-project/src'
RETURN n;

// 6. UserService의 메소드들
MATCH (service:CodeNode:Class {name: 'UserService'})
  -[:CONTAINS]->(method:CodeNode:Method)
WHERE service.project_id = '/Users/stoni/Projects/p2p/p2p-codegraph/test-project/src'
RETURN service.name, method.name, method.line
ORDER BY method.line;

// 7. 모든 CALLS 관계 확인
MATCH (m1:CodeNode:Method)-[r:CALLS]->(m2)
WHERE m1.project_id = '/Users/stoni/Projects/p2p/p2p-codegraph/test-project/src'
RETURN m1.name as Caller, type(r) as Relation, m2.name as Callee
LIMIT 20;

// 8. create 메소드 상세 확인
MATCH (m:CodeNode:Method {name: 'create'})
WHERE m.project_id = '/Users/stoni/Projects/p2p/p2p-codegraph/test-project/src'
RETURN m.name, m.line, m.file_path, m.signature, labels(m);

// 9. create 메소드에서 나가는 모든 관계
MATCH (m:CodeNode:Method {name: 'create'})-[r]->(target)
WHERE m.project_id = '/Users/stoni/Projects/p2p/p2p-codegraph/test-project/src'
RETURN m.name, type(r), labels(target), target.name;

// 10. createUser 메소드로 들어오는 모든 관계
MATCH (source)-[r]->(m:CodeNode:Method {name: 'createUser'})
WHERE m.project_id = '/Users/stoni/Projects/p2p/p2p-codegraph/test-project/src'
RETURN labels(source), source.name, type(r), m.name;


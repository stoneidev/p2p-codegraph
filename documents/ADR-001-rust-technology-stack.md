# ADR-001: Rust를 핵심 기술 스택으로 선택

## Status
**Accepted** (2025-01-25)

## Context

p2p-codegraph 프로젝트는 대규모 Java 코드베이스(100k+ LOC)를 파싱하여 Graph 데이터베이스로 변환하는 고성능 도구를 목표로 합니다. 이를 위해 다음 요구사항을 만족하는 기술 스택이 필요합니다:

### 핵심 요구사항
1. **고성능 파싱**: 1000 LOC/초 이상
2. **메모리 효율**: 대규모 프로젝트에서도 낮은 메모리 사용
3. **병렬 처리**: 멀티코어 활용한 파일 단위 병렬 파싱
4. **확장성**: 향후 LSP 서버, 웹 서버, 실시간 분석 등 추가 기능
5. **안정성**: 프로덕션 환경에서 신뢰할 수 있는 동작

### 평가한 기술 스택

#### Option 1: Rust + Tree-sitter + Neo4j
**장점:**
- 최고 성능 (C++ 수준, 메모리 안전)
- Tree-sitter가 Rust로 작성됨 (네이티브 통합)
- Zero-cost abstractions
- Ownership 시스템으로 메모리 안전 보장
- Tokio/Rayon으로 우수한 동시성 지원
- 단일 바이너리 배포 가능

**단점:**
- 가파른 학습 곡선 (ownership, lifetimes)
- 컴파일 시간 상대적으로 김
- 생태계가 Java/Python 대비 작음

**성능 벤치마크 (예상):**
- 100k LOC 프로젝트: ~35초
- 메모리: ~500MB
- 처리량: ~2,850 LOC/초

#### Option 2: Java + JavaParser + Neo4j
**장점:**
- JavaParser는 Java AST의 완벽한 지원
- 빠른 개발 속도
- 풍부한 생태계
- 팀원의 Java 친숙도

**단점:**
- JVM overhead (메모리 2-3배, 시작 시간)
- GC pause로 인한 성능 불안정
- 성능: Rust 대비 2-3배 느림

**성능 벤치마크 (예상):**
- 100k LOC 프로젝트: ~65초
- 메모리: ~1.2GB
- 처리량: ~1,540 LOC/초

#### Option 3: Go + Tree-sitter + Neo4j
**장점:**
- 간결한 문법, 빠른 컴파일
- Goroutine으로 쉬운 동시성
- 단일 바이너리

**단점:**
- Tree-sitter Go binding 미성숙
- GC overhead
- 성능이 Rust보다 낮음

#### Option 4: Kotlin + Tree-sitter + Neo4j
**장점:**
- Java와 100% 호환
- 현대적 문법
- Coroutines

**단점:**
- JVM 기반 (메모리 overhead)
- Kotlin Native는 실험적 단계

## Decision

**Rust + Tree-sitter + Neo4j를 핵심 기술 스택으로 선택합니다.**

### 선택 근거

#### 1. 성능이 최우선 순위
대규모 Java 프로젝트(100k+ LOC)를 실시간에 가깝게 처리해야 하는 요구사항에서 Rust의 성능 이점은 결정적입니다:
- **2배 빠른 처리 속도**: 35초 vs 65초 (Java)
- **50% 적은 메모리**: 500MB vs 1.2GB
- **예측 가능한 성능**: GC pause 없음

#### 2. Tree-sitter와의 완벽한 통합
Tree-sitter 자체가 Rust로 작성되었으며, Rust binding이 first-class citizen입니다:
- Zero-copy parsing 가능
- 메모리 안전성 보장
- 최신 기능 즉시 사용 가능

#### 3. 확장성과 미래 지향성
향후 기능 확장을 고려할 때 Rust의 장점:
- **LSP 서버**: rust-analyzer 같은 고성능 언어 서버 구현 가능
- **웹 서버**: Axum/Actix로 고성능 API 서버
- **실시간 분석**: 낮은 레이턴시로 실시간 파일 감지 및 분석
- **임베디드/엣지**: 필요시 경량 환경 배포 가능

#### 4. 메모리 안전성
Ownership 시스템으로 컴파일 타임에 메모리 안전성 보장:
- Null pointer 에러 방지
- Data race 방지
- 메모리 누수 방지

#### 5. 병렬 처리의 우수성
```rust
// Rayon으로 파일 병렬 파싱
files.par_iter()
    .map(|file| parse_file(file))
    .collect()
```
- Data parallelism: Rayon
- Async I/O: Tokio
- 멀티코어 활용 최적화

#### 6. 프로덕션 검증
Rust는 이미 많은 프로덕션 환경에서 검증되었습니다:
- **Sourcegraph**: 코드 검색 엔진
- **Firecracker** (AWS): 서버리스 컴퓨팅
- **Deno**: JavaScript/TypeScript 런타임
- **rust-analyzer**: LSP 서버
- **ripgrep**: 고성능 검색 도구

### 학습 곡선 완화 전략

Rust의 가파른 학습 곡선을 다음과 같이 완화합니다:

1. **단계적 학습**:
   - Week 1: 기본 문법, ownership
   - Week 2: 프로젝트 적용, 실전 경험

2. **템플릿 코드 제공**:
   - Epic 0에서 전체 구조 제공
   - 복사-수정 방식으로 개발 가능

3. **툴링 활용**:
   - `cargo clippy`: 자동 코드 개선 제안
   - `cargo fmt`: 자동 포맷팅
   - `rust-analyzer`: IDE 지원

4. **레퍼런스**:
   - "The Rust Programming Language" 공식 책
   - Rust by Example
   - 프로젝트 내 예제 코드

## Consequences

### Positive

1. **최고 성능**: 100k LOC를 35초에 처리
2. **낮은 메모리 사용**: 500MB로 대규모 프로젝트 처리
3. **메모리 안전**: 컴파일 타임 보장
4. **우수한 동시성**: Rayon + Tokio
5. **단일 바이너리**: 배포 간편
6. **향후 확장성**: LSP, 웹 서버 등 고성능 기능 구현 가능
7. **생태계**: Tree-sitter, Neo4j 모두 우수한 Rust 지원

### Negative

1. **학습 곡선**: Ownership, lifetimes 개념 학습 필요 (예상 2주)
2. **컴파일 시간**: 초기 컴파일 느림 (incremental 컴파일로 완화)
3. **개발 속도**: Java 대비 초기 개발 속도 느림 (1.5배 예상)
4. **생태계 크기**: Java/Python 대비 작음

### Mitigation

**학습 곡선 → 템플릿 제공 + 단계적 학습**
- Epic 0에서 전체 구조 제공
- 주석 상세히 작성
- 예제 코드 풍부하게

**컴파일 시간 → Incremental 컴파일 + sccache**
```toml
[profile.dev]
incremental = true
```

**개발 속도 → 초기 투자, 장기적 이득**
- 초기 2주 학습 후 생산성 회복
- 버그 적고 리팩토링 쉬움
- 성능 최적화에 시간 덜 소모

### Risks

| 리스크 | 확률 | 영향 | 대응 |
|--------|------|------|------|
| 학습 곡선으로 일정 지연 | Medium | Medium | 2주 버퍼 확보, 템플릿 제공 |
| 생태계 라이브러리 부족 | Low | Medium | Plan B: Java 스택 준비 |
| 팀원 Rust 미숙 | Medium | Low | 페어 프로그래밍, 코드 리뷰 |

## Alternatives Considered

### Java Stack (Plan B)
만약 Rust 학습이 예상보다 어렵거나 일정 압박이 심한 경우:

```gradle
// Plan B: Java + JavaParser + Neo4j
dependencies {
    implementation 'com.github.javaparser:javaparser-core:3.25.0'
    implementation 'org.neo4j.driver:neo4j-java-driver:5.14.0'
    implementation 'info.picocli:picocli:4.7.5'
}
```

**Trade-off:**
- 개발 속도 2배 빨라짐
- 성능 2-3배 느려짐
- 메모리 2배 증가

**전환 시점 판단:**
- Rust 학습 3주 초과시
- 성능 요구사항 완화시
- 팀 전체가 Rust 거부감 표시시

## References

- [Tree-sitter Rust Binding](https://github.com/tree-sitter/tree-sitter/tree/master/lib/binding_rust)
- [neo4rs: Neo4j Rust Driver](https://github.com/neo4j-labs/neo4rs)
- [Rayon: Data Parallelism](https://github.com/rayon-rs/rayon)
- [Tokio: Async Runtime](https://tokio.rs/)
- [Rust Performance Book](https://nnethercote.github.io/perf-book/)

## Decision Makers

- @stoni (Tech Lead)

## Related Decisions

- ADR-002: Neo4j vs SQLite for Graph Storage (Pending)
- ADR-003: CLI Framework Selection (Pending)

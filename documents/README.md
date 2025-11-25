# P2P CodeGraph Documentation

이 디렉토리는 p2p-codegraph 프로젝트의 모든 문서를 포함합니다.

## 문서 목록

### 1. [ADR-001: Rust 기술 스택 선택](ADR-001-rust-technology-stack.md)
**Architecture Decision Record**

Rust를 핵심 기술 스택으로 선택한 이유와 배경을 설명합니다.

**주요 내용:**
- 4가지 기술 스택 후보 비교 (Rust, Java, Go, Kotlin)
- Rust 선택 근거 (성능, 메모리 안전, 확장성)
- Trade-offs 및 완화 전략
- Plan B (Java 스택)

**읽어야 할 사람:**
- 프로젝트 시작하는 모든 개발자
- 기술 스택에 대한 의사결정 이해 필요한 사람

---

### 2. [ARCHITECTURE.md](ARCHITECTURE.md)
**전체 시스템 아키텍처**

p2p-codegraph의 전체 아키텍처를 설명합니다.

**주요 내용:**
- High-level architecture
- Component 별 상세 설계
  - Parser Engine
  - Graph Engine
  - AI Agent Engine ⭐
- Data flow (프로젝트 초기화, 코드 삽입)
- 성능 목표
- 확장성 및 모니터링

**읽어야 할 사람:**
- 전체 시스템을 이해하려는 개발자
- 새로운 컴포넌트 추가하는 개발자
- 성능 최적화 담당자

---

### 3. [PROJECT-STRUCTURE.md](PROJECT-STRUCTURE.md)
**프로젝트 디렉토리 구조**

소스 코드 디렉토리 구조와 각 파일의 역할을 설명합니다.

**주요 내용:**
- 디렉토리 구조 전체 개요
- 각 모듈별 상세 설명
  - `src/cli/`: CLI 레이어
  - `src/parser/`: 파서 엔진
  - `src/graph/`: Graph 엔진
  - `src/agent/`: AI 에이전트 (Epic 8)
- 주요 파일 예제 코드
- 개발 워크플로우

**읽어야 할 사람:**
- 코드베이스에 처음 기여하는 개발자
- 특정 기능을 어디에 추가할지 고민하는 개발자
- 코드 리뷰어

---

## 문서 작성 가이드

### ADR (Architecture Decision Record) 작성

새로운 중요한 기술적 결정이 있을 때:

```markdown
# ADR-XXX: [결정 제목]

## Status
Proposed/Accepted/Deprecated

## Context
배경 및 문제 상황

## Decision
내린 결정

## Consequences
결과 (장점/단점)

## Alternatives Considered
고려했던 대안들
```

**예시:**
- ADR-002: Neo4j vs SQLite for Graph Storage
- ADR-003: Async vs Sync API Design
- ADR-004: Multi-language Support Strategy

### 문서 업데이트 주기

| 문서 | 업데이트 주기 | 담당자 |
|------|--------------|--------|
| ADR | 중요 결정시 | Tech Lead |
| ARCHITECTURE.md | Epic 완료시 | 구현 담당자 |
| PROJECT-STRUCTURE.md | 디렉토리 변경시 | 변경자 |
| API.md | API 변경시 | 구현 담당자 |

---

## 추가 예정 문서

### API.md (Epic 3 이후)
```markdown
# API Documentation

## REST API
GET /api/graph/nodes
POST /api/graph/query

## WebSocket API
WS /api/graph/watch
```

### CONTRIBUTING.md (Epic 10)
```markdown
# Contributing Guide

## Development Setup
## Code Style
## PR Process
## Release Process
```

### DEPLOYMENT.md (Epic 10)
```markdown
# Deployment Guide

## Docker
## Kubernetes
## Cloud (AWS/GCP/Azure)
```

---

## 문서 규칙

### 1. Markdown 스타일

- 제목: `#`, `##`, `###` 사용
- 코드 블록: 언어 명시 (```rust, ```bash)
- 링크: 상대 경로 사용 `[text](./file.md)`

### 2. 코드 예제

실제 동작하는 코드만 포함:

```rust
// ✅ Good: 실제 동작하는 코드
let parser = Parser::new()?;
let result = parser.parse_file("test.java")?;

// ❌ Bad: 의사 코드
let parser = create_parser();
let result = parser.parse(file);
```

### 3. 다이어그램

ASCII art 또는 Mermaid 사용:

```
┌─────────┐     ┌─────────┐
│  Parser │ --> │  Graph  │
└─────────┘     └─────────┘
```

### 4. 버전 관리

문서 하단에 메타데이터 추가:

```markdown
---
**Last Updated**: 2025-01-25
**Version**: 0.1.0
**Status**: Draft/Stable
```

---

## 빠른 참조

### 처음 시작하는 개발자

1. [ADR-001](ADR-001-rust-technology-stack.md) - 왜 Rust인가?
2. [ARCHITECTURE.md](ARCHITECTURE.md) - 전체 구조
3. [PROJECT-STRUCTURE.md](PROJECT-STRUCTURE.md) - 코드 위치

### 특정 작업별

**Parser 수정:**
1. PROJECT-STRUCTURE.md → `src/parser/` 섹션
2. ARCHITECTURE.md → Parser Engine

**Graph 쿼리 추가:**
1. ARCHITECTURE.md → Graph Engine
2. PROJECT-STRUCTURE.md → `src/graph/`

**AI 기능 개발 (Epic 8):**
1. ARCHITECTURE.md → AI Agent Engine
2. PROJECT-STRUCTURE.md → `src/agent/`
3. 특히 `location.rs` (핵심 차별점!)

---

## 문서 품질 체크리스트

문서 작성/업데이트 시 확인:

- [ ] 코드 예제가 실제로 동작하는가?
- [ ] 링크가 깨지지 않았는가?
- [ ] 최신 버전과 일치하는가?
- [ ] 다른 문서와 일관성 있는가?
- [ ] Last Updated 날짜 업데이트했는가?

---

## 연락처

문서 관련 질문이나 제안:
- GitHub Issues: [github.com/your-org/p2p-codegraph/issues](https://github.com)
- Email: your-email@example.com

---

**마지막 업데이트**: 2025-01-25

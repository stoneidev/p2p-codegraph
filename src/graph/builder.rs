use crate::{
    graph::{CodeGraph, Edge, EdgeType, Node, NodeType},
    parser::ParsedFile,
};
use serde_json::json;
use std::collections::HashMap;

/// Utility helpers to transform parsed AST structures into graph nodes/edges.
pub struct GraphBuilder;

impl GraphBuilder {
    pub fn ingest_file(graph: &mut CodeGraph, parsed: &ParsedFile) {
        Self::ingest_file_with_options(graph, parsed, true);
    }
    
    pub fn ingest_file_nodes_only(graph: &mut CodeGraph, parsed: &ParsedFile) {
        Self::ingest_file_with_options(graph, parsed, false);
    }
    
    fn ingest_file_with_options(graph: &mut CodeGraph, parsed: &ParsedFile, include_calls: bool) {
        let package = parsed.package.clone();
        let file_path = parsed.path.display().to_string();

        // Import 노드 추가
        for import in &parsed.imports {
            let import_id = Self::import_id(&import.path);
            let mut import_metadata = HashMap::new();
            import_metadata.insert("path".into(), json!(import.path.clone()));
            if let Some(pkg) = &package {
                import_metadata.insert("package".into(), json!(pkg));
            }

            graph.add_node(Node {
                id: import_id.clone(),
                node_type: NodeType::Import,
                name: Self::extract_class_name_from_import(&import.path),
                file: file_path.clone(),
                line: import.line,
                metadata: import_metadata,
            });
        }

        for class in &parsed.classes {
            let class_id = Self::class_id(&package, &class.name);
            let mut class_metadata = HashMap::new();

            if let Some(pkg) = &package {
                class_metadata.insert("package".into(), json!(pkg));
            }

            if !class.modifiers.is_empty() {
                class_metadata.insert("modifiers".into(), json!(class.modifiers));
            }

            if let Some(parent) = &class.extends {
                class_metadata.insert("extends".into(), json!(parent));
            }

            if !class.implements.is_empty() {
                class_metadata.insert("implements".into(), json!(class.implements));
            }

            graph.add_node(Node {
                id: class_id.clone(),
                node_type: NodeType::Class,
                name: class.name.clone(),
                file: file_path.clone(),
                line: class.line,
                metadata: class_metadata,
            });

            if let Some(parent) = &class.extends {
                let parent_id = Self::class_id(&package, parent);
                graph.add_edge(Edge {
                    from: class_id.clone(),
                    to: parent_id,
                    edge_type: EdgeType::Extends,
                });
            }

            for interface in &class.implements {
                let interface_id = Self::class_id(&package, interface);
                graph.add_edge(Edge {
                    from: class_id.clone(),
                    to: interface_id,
                    edge_type: EdgeType::Implements,
                });
            }

            for method in &class.methods {
                let method_id = Self::method_id(&class_id, &method.name);
                let mut method_metadata = HashMap::new();
                method_metadata.insert("class".into(), json!(class.name));
                method_metadata.insert("returnType".into(), json!(method.return_type));
                if let Some(pkg) = &package {
                    method_metadata.insert("package".into(), json!(pkg));
                }

                if !method.parameters.is_empty() {
                    let params: Vec<_> = method
                        .parameters
                        .iter()
                        .map(|param| json!({"name": param.name, "type": param.param_type}))
                        .collect();
                    method_metadata.insert("parameters".into(), json!(params));
                }

                if !method.modifiers.is_empty() {
                    method_metadata.insert("modifiers".into(), json!(method.modifiers));
                }

                graph.add_node(Node {
                    id: method_id.clone(),
                    node_type: NodeType::Method,
                    name: method.name.clone(),
                    file: file_path.clone(),
                    line: method.line,
                    metadata: method_metadata,
                });

                graph.add_edge(Edge {
                    from: class_id.clone(),
                    to: method_id.clone(),
                    edge_type: EdgeType::Contains,
                });

                // Method call edges 추가 (only if include_calls is true)
                if include_calls {
                for call in &method.calls {
                    if call.method_name.is_empty() {
                        continue;
                    }
                    
                    // Debug output (disabled)

                    // Strategy 1: 같은 클래스 내의 메소드 호출
                    if call.target.is_empty() 
                        || call.target == "this" 
                        || call.target == class.name {
                        let target_method_id = Self::method_id(&class_id, &call.method_name);
                        graph.add_edge(Edge {
                            from: method_id.clone(),
                            to: target_method_id,
                            edge_type: EdgeType::Calls,
                        });
                        continue;
                    }

                    // Strategy 2: target을 클래스 이름으로 간주 (같은 package 내)
                    let target_class_id = Self::class_id(&package, &call.target);
                    if graph.get_node(&target_class_id).is_some() {
                        let target_method_id = Self::method_id(&target_class_id, &call.method_name);
                        graph.add_edge(Edge {
                            from: method_id.clone(),
                            to: target_method_id,
                            edge_type: EdgeType::Calls,
                        });
                        continue;
                    }

                    // Strategy 3: 변수명을 클래스명으로 변환 + Import 활용
                    // userService -> UserService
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

                    // Strategy 4: 변수명 기반으로 클래스 찾고, 해당 클래스의 메소드 매칭
                    // userService -> UserService 클래스의 모든 인스턴스 검색
                    
                    let matching_methods: Vec<_> = graph
                        .nodes()
                        .filter(|n| {
                            if n.node_type != NodeType::Method || n.name != call.method_name {
                                return false;
                            }
                            // 메소드의 클래스 이름 확인 (metadata에서)
                            if let Some(class_name_value) = n.metadata.get("class") {
                                if let Some(class_name_str) = class_name_value.as_str() {
                                    return class_name_str == potential_class_name;
                                }
                            }
                            false
                        })
                        .collect();

                    if matching_methods.len() == 1 {
                        graph.add_edge(Edge {
                            from: method_id.clone(),
                            to: matching_methods[0].id.clone(),
                            edge_type: EdgeType::Calls,
                        });
                        continue;
                    } else if matching_methods.len() > 1 {
                    }
                    
                    // Strategy 4b: Fallback to any method with matching name (if unique)
                    let all_method_nodes: Vec<_> = graph
                        .nodes()
                        .filter(|n| {
                            n.node_type == NodeType::Method 
                            && n.name == call.method_name
                            && n.id != method_id  // 자기 자신 제외
                        })
                        .collect();

                    // 같은 이름의 메소드가 하나만 있으면 연결 (ambiguity 없음)
                    if all_method_nodes.len() == 1 {
                        graph.add_edge(Edge {
                            from: method_id.clone(),
                            to: all_method_nodes[0].id.clone(),
                            edge_type: EdgeType::Calls,
                        });
                        continue;
                    }

                    // Strategy 5: Import된 클래스의 정적 메소드 호출
                    // 예: System.out.println -> target="System.out", method="println"
                    // Import 목록에서 target을 포함하는 것 찾기
                    for import in &parsed.imports {
                        if import.path.contains(&call.target) 
                            || import.path.ends_with(&call.target) {
                            // 외부 라이브러리 호출로 기록 (엣지는 생성하지 않음)
                            // 나중에 metrics에서 사용할 수 있도록 metadata에 기록 가능
                            break;
                        }
                    }

                    // 매칭 실패 - 외부 호출이거나 타입 추론이 필요한 경우
                    // 엣지를 생성하지 않음 (나중에 개선 가능)
                }
                } // end if include_calls
            }

            // Import edges 추가 (클래스가 import를 사용하는 관계)
            for import in &parsed.imports {
                let import_id = Self::import_id(&import.path);
                if graph.get_node(&import_id).is_some() {
                    graph.add_edge(Edge {
                        from: class_id.clone(),
                        to: import_id,
                        edge_type: EdgeType::Imports,
                    });
                }
            }
        }
    }

    fn class_id(package: &Option<String>, class_name: &str) -> String {
        match package {
            Some(pkg) if !pkg.is_empty() => format!("class:{}::{}", pkg, class_name),
            _ => format!("class:{}", class_name),
        }
    }

    fn method_id(class_id: &str, method_name: &str) -> String {
        format!("method:{}::{}", class_id, method_name)
    }

    fn import_id(import_path: &str) -> String {
        format!("import:{}", import_path.replace('.', "::"))
    }

    fn extract_class_name_from_import(import_path: &str) -> String {
        // java.util.List -> List
        // com.example.User -> User
        import_path
            .split('.')
            .last()
            .unwrap_or(import_path)
            .to_string()
    }

    fn variable_to_class_name(variable_name: &str) -> String {
        // userService -> UserService
        // orderService -> OrderService
        // user -> User
        if variable_name.is_empty() {
            return variable_name.to_string();
        }
        
        let mut chars = variable_name.chars();
        if let Some(first_char) = chars.next() {
            first_char.to_uppercase().chain(chars).collect()
        } else {
            variable_name.to_string()
        }
    }
}

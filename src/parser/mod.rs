// Parser module
// Java source code parsing using Tree-sitter

use anyhow::Result;
use std::path::Path;
use tree_sitter::{Node as TsNode, Parser as TsParser};

pub struct Parser {
    ts_parser: TsParser,
}

impl Parser {
    pub fn new() -> Result<Self> {
        let mut ts_parser = TsParser::new();
        ts_parser.set_language(tree_sitter_java::language())?;

        Ok(Self { ts_parser })
    }

    pub fn parse_string(&mut self, source: &str) -> Result<ParsedFile> {
        let tree = self
            .ts_parser
            .parse(source, None)
            .ok_or_else(|| anyhow::anyhow!("Failed to parse source code"))?;

        let root_node = tree.root_node();
        let visitor = AstVisitor::new(source);
        visitor.visit(root_node)
    }

    pub fn parse_file(&mut self, path: &Path) -> Result<ParsedFile> {
        let source = std::fs::read_to_string(path)?;
        let mut parsed = self.parse_string(&source)?;
        parsed.path = path.to_path_buf();
        Ok(parsed)
    }
}

#[derive(Debug, Clone, Default, serde::Serialize, serde::Deserialize)]
pub struct ParsedFile {
    pub path: std::path::PathBuf,
    pub package: Option<String>,
    pub imports: Vec<Import>,
    pub classes: Vec<ClassDeclaration>,
}

#[derive(Debug, Clone, serde::Serialize, serde::Deserialize)]
pub struct Import {
    pub path: String,
    pub line: usize,
}

#[derive(Debug, Clone, serde::Serialize, serde::Deserialize)]
pub struct ClassDeclaration {
    pub name: String,
    pub extends: Option<String>,
    pub implements: Vec<String>,
    pub modifiers: Vec<String>,
    pub methods: Vec<MethodDeclaration>,
    pub line: usize,
}

#[derive(Debug, Clone, serde::Serialize, serde::Deserialize)]
pub struct MethodDeclaration {
    pub name: String,
    pub return_type: String,
    pub parameters: Vec<Parameter>,
    pub modifiers: Vec<String>,
    pub calls: Vec<MethodCall>,
    pub line: usize,
}

#[derive(Debug, Clone, serde::Serialize, serde::Deserialize)]
pub struct MethodCall {
    pub target: String,
    pub method_name: String,
    pub line: usize,
}

#[derive(Debug, Clone, serde::Serialize, serde::Deserialize)]
pub struct Parameter {
    pub name: String,
    pub param_type: String,
}

struct AstVisitor<'a> {
    source: &'a str,
}

impl<'a> AstVisitor<'a> {
    fn new(source: &'a str) -> Self {
        Self { source }
    }

    fn visit(&self, node: TsNode) -> Result<ParsedFile> {
        let mut parsed = ParsedFile::default();

        self.visit_node(node, &mut parsed)?;

        Ok(parsed)
    }

    fn visit_node(&self, node: TsNode, parsed: &mut ParsedFile) -> Result<()> {
        match node.kind() {
            "program" | "compilation_unit" => {
                // Java의 최상위 노드는 compilation_unit일 수 있음
                for child in node.children(&mut node.walk()) {
                    self.visit_node(child, parsed)?;
                }
            }
            "package_declaration" => {
                // package_declaration의 구조: package_declaration -> scoped_identifier
                let package_name = if let Some(name_node) = node.child_by_field_name("name") {
                    self.node_text(name_node)
                } else {
                    // 직접 자식에서 scoped_identifier 찾기
                    let mut package_parts = Vec::new();
                    for child in node.children(&mut node.walk()) {
                        if child.kind() == "scoped_identifier" || child.kind() == "identifier" {
                            package_parts.push(self.node_text(child));
                        }
                    }
                    package_parts.join(".")
                };
                if !package_name.is_empty() {
                    parsed.package = Some(package_name);
                }
            }
            "import_declaration" => {
                // import_declaration의 구조 확인
                let import_path = if let Some(path_node) = node.child_by_field_name("path") {
                    self.node_text(path_node)
                } else {
                    // 직접 자식에서 scoped_identifier 찾기
                    let mut path_parts = Vec::new();
                    for child in node.children(&mut node.walk()) {
                        match child.kind() {
                            "scoped_identifier" | "identifier" => {
                                path_parts.push(self.node_text(child));
                            }
                            "asterisk" => {
                                path_parts.push("*".to_string());
                            }
                            _ => {}
                        }
                    }
                    path_parts.join(".")
                };
                if !import_path.is_empty() {
                    parsed.imports.push(Import {
                        path: import_path,
                        line: node.start_position().row + 1,
                    });
                }
            }
            "class_declaration" => {
                if let Some(class) = self.visit_class(node)? {
                    parsed.classes.push(class);
                }
            }
            _ => {
                for child in node.children(&mut node.walk()) {
                    self.visit_node(child, parsed)?;
                }
            }
        }
        Ok(())
    }

    fn visit_class(&self, node: TsNode) -> Result<Option<ClassDeclaration>> {
        let name = if let Some(name_node) = node.child_by_field_name("name") {
            self.node_text(name_node)
        } else {
            return Ok(None);
        };

        let mut class = ClassDeclaration {
            name,
            extends: None,
            implements: Vec::new(),
            modifiers: Vec::new(),
            methods: Vec::new(),
            line: node.start_position().row + 1,
        };

        // Visit class body for methods
        if let Some(body) = node.child_by_field_name("body") {
            for child in body.children(&mut body.walk()) {
                if child.kind() == "method_declaration" {
                    if let Some(method) = self.visit_method(child)? {
                        class.methods.push(method);
                    }
                }
            }
        }

        Ok(Some(class))
    }

    fn visit_method(&self, node: TsNode) -> Result<Option<MethodDeclaration>> {
        let name = if let Some(name_node) = node.child_by_field_name("name") {
            self.node_text(name_node)
        } else {
            return Ok(None);
        };

        let return_type = if let Some(type_node) = node.child_by_field_name("type") {
            self.node_text(type_node)
        } else {
            "void".to_string()
        };

        let mut calls = Vec::new();

        // 메소드 본문에서 메소드 호출 추출
        if let Some(body) = node.child_by_field_name("body") {
            self.extract_method_calls(body, &mut calls);
        }

        let method = MethodDeclaration {
            name,
            return_type,
            parameters: Vec::new(),
            modifiers: Vec::new(),
            calls,
            line: node.start_position().row + 1,
        };

        Ok(Some(method))
    }

    fn extract_method_calls(&self, node: TsNode, calls: &mut Vec<MethodCall>) {
        match node.kind() {
            "method_invocation" => {
                if let Some(name_node) = node.child_by_field_name("name") {
                    let method_name = self.node_text(name_node);

                    // 객체나 클래스 이름 추출 시도
                    let target = if let Some(object_node) = node.child_by_field_name("object") {
                        self.node_text(object_node)
                    } else {
                        "unknown".to_string()
                    };

                    calls.push(MethodCall {
                        target,
                        method_name,
                        line: node.start_position().row + 1,
                    });
                }
            }
            _ => {
                // 재귀적으로 자식 노드 방문
                for child in node.children(&mut node.walk()) {
                    self.extract_method_calls(child, calls);
                }
            }
        }
    }

    fn node_text(&self, node: TsNode) -> String {
        node.utf8_text(self.source.as_bytes())
            .unwrap_or("")
            .to_string()
    }
}

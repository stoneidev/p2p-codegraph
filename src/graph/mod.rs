// Graph module
// Code graph representation and management

mod builder;
mod neo4j;

pub use builder::GraphBuilder;
pub use neo4j::{GraphStats, Neo4jClient, Neo4jConfig};

use serde::{Deserialize, Serialize};
use std::collections::HashMap;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Node {
    pub id: String,
    pub node_type: NodeType,
    pub name: String,
    pub file: String,
    pub line: usize,
    pub metadata: HashMap<String, serde_json::Value>,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub enum NodeType {
    Package,
    Class,
    Method,
    Field,
    Import,
}

impl NodeType {
    pub fn label(&self) -> &'static str {
        match self {
            NodeType::Package => "Package",
            NodeType::Class => "Class",
            NodeType::Method => "Method",
            NodeType::Field => "Field",
            NodeType::Import => "Import",
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Edge {
    pub from: String,
    pub to: String,
    pub edge_type: EdgeType,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub enum EdgeType {
    Calls,
    Extends,
    Implements,
    Contains,
    Imports,
    Uses,
}

impl EdgeType {
    pub fn rel_type(&self) -> &'static str {
        match self {
            EdgeType::Calls => "CALLS",
            EdgeType::Extends => "EXTENDS",
            EdgeType::Implements => "IMPLEMENTS",
            EdgeType::Contains => "CONTAINS",
            EdgeType::Imports => "IMPORTS",
            EdgeType::Uses => "USES",
        }
    }
}

pub struct CodeGraph {
    nodes: HashMap<String, Node>,
    edges: Vec<Edge>,
}

impl CodeGraph {
    pub fn new() -> Self {
        Self {
            nodes: HashMap::new(),
            edges: Vec::new(),
        }
    }

    pub fn add_node(&mut self, node: Node) {
        self.nodes.insert(node.id.clone(), node);
    }

    pub fn add_edge(&mut self, edge: Edge) {
        self.edges.push(edge);
    }

    pub fn node_count(&self) -> usize {
        self.nodes.len()
    }

    pub fn edge_count(&self) -> usize {
        self.edges.len()
    }

    pub fn get_node(&self, id: &str) -> Option<&Node> {
        self.nodes.get(id)
    }

    pub fn nodes(&self) -> impl Iterator<Item = &Node> {
        self.nodes.values()
    }

    pub fn edges(&self) -> impl Iterator<Item = &Edge> {
        self.edges.iter()
    }
}

impl Default for CodeGraph {
    fn default() -> Self {
        Self::new()
    }
}

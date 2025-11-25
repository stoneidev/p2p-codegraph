use crate::graph::CodeGraph;
use anyhow::{Context, Result};
use neo4rs::{query, ConfigBuilder, Graph};
use std::{collections::BTreeMap, env, fs, path::Path};

#[derive(Debug, Clone)]
pub struct Neo4jConfig {
    pub uri: String,
    pub username: String,
    pub password: String,
    pub database: String,
}

impl Neo4jConfig {
    pub fn new(
        uri: impl Into<String>,
        username: impl Into<String>,
        password: impl Into<String>,
        database: impl Into<String>,
    ) -> Self {
        Self {
            uri: uri.into(),
            username: username.into(),
            password: password.into(),
            database: database.into(),
        }
    }

    pub fn from_env() -> Result<Self> {
        let uri = env::var("NEO4J_URI").context("`NEO4J_URI` is not set")?;
        let username = env::var("NEO4J_USERNAME").context("`NEO4J_USERNAME` is not set")?;
        let password = env::var("NEO4J_PASSWORD").context("`NEO4J_PASSWORD` is not set")?;
        let database = env::var("NEO4J_DATABASE").context("`NEO4J_DATABASE` is not set")?;

        Ok(Self::new(uri, username, password, database))
    }

    pub fn write_env_file(&self, env_path: impl AsRef<Path>) -> Result<()> {
        let env_path = env_path.as_ref();
        let mut entries = if env_path.exists() {
            parse_env_file(env_path)?
        } else {
            BTreeMap::new()
        };

        entries.insert("NEO4J_URI".into(), self.uri.clone());
        entries.insert("NEO4J_USERNAME".into(), self.username.clone());
        entries.insert("NEO4J_PASSWORD".into(), self.password.clone());
        entries.insert("NEO4J_DATABASE".into(), self.database.clone());

        let serialized: String = entries
            .into_iter()
            .map(|(key, value)| format!("{key}={value}\n"))
            .collect();

        if let Some(parent) = env_path.parent() {
            if !parent.as_os_str().is_empty() {
                fs::create_dir_all(parent)?;
            }
        }

        fs::write(env_path, serialized)?;
        Ok(())
    }

    pub fn sanitized_uri(&self) -> String {
        Self::normalize_uri(&self.uri)
    }

    fn normalize_uri(uri: &str) -> String {
        let trimmed = uri.trim();
        if let Some(stripped) = trimmed.strip_prefix("neo4j://") {
            stripped.trim_end_matches('/').to_string()
        } else if let Some(stripped) = trimmed.strip_prefix("bolt://") {
            stripped.trim_end_matches('/').to_string()
        } else {
            trimmed.to_string()
        }
    }
}

fn parse_env_file(path: &Path) -> Result<BTreeMap<String, String>> {
    let mut map = BTreeMap::new();
    let content = fs::read_to_string(path)?;

    for line in content.lines() {
        let trimmed = line.trim();
        if trimmed.is_empty() || trimmed.starts_with('#') {
            continue;
        }

        if let Some((key, value)) = trimmed.split_once('=') {
            map.insert(key.trim().to_string(), value.trim().to_string());
        }
    }

    Ok(map)
}

pub struct Neo4jClient {
    graph: Graph,
    config: Neo4jConfig,
}

impl Neo4jClient {
    pub async fn connect(config: Neo4jConfig) -> Result<Self> {
        let sanitized_uri = config.sanitized_uri();
        let builder = ConfigBuilder::default()
            .uri(sanitized_uri)
            .user(config.username.clone())
            .password(config.password.clone())
            .db(config.database.clone())
            .build()
            .context("Neo4j configuration is invalid")?;

        let graph = Graph::connect(builder)
            .await
            .context("Neo4j connection failed")?;

        Ok(Self { graph, config })
    }

    pub fn config(&self) -> &Neo4jConfig {
        &self.config
    }

    pub async fn verify_connection(&self) -> Result<()> {
        self.graph
            .run(query("RETURN 1 as ok"))
            .await
            .context("Neo4j connectivity check failed")
    }

    pub async fn clear_project(&self, project_id: &str) -> Result<()> {
        let cypher = "MATCH (n:CodeNode {project_id: $project_id}) DETACH DELETE n";
        self.graph
            .run(query(cypher).param("project_id", project_id.to_string()))
            .await
            .with_context(|| format!("Failed to clear previous nodes for project `{project_id}`"))
    }

    pub async fn persist_graph(&self, project_id: &str, code_graph: &CodeGraph) -> Result<()> {
        let mut txn = self
            .graph
            .start_txn()
            .await
            .context("Failed to start Neo4j transaction")?;

        for node in code_graph.nodes() {
            let metadata =
                serde_json::to_string(&node.metadata).unwrap_or_else(|_| "{}".to_string());
            let label = node.node_type.label();
            let cypher = format!(
                "MERGE (n:CodeNode:{label} {{id: $id}})
                 SET n.name = $name,
                     n.file = $file,
                     n.line = $line,
                     n.project_id = $project_id,
                     n.node_type = $node_type,
                     n.metadata = $metadata"
            );

            txn.run(
                query(&cypher)
                    .param("id", node.id.clone())
                    .param("name", node.name.clone())
                    .param("file", node.file.clone())
                    .param("line", node.line as i64)
                    .param("project_id", project_id.to_string())
                    .param("node_type", label)
                    .param("metadata", metadata),
            )
            .await
            .with_context(|| format!("Failed to upsert node `{}`", node.id))?;
        }

        for edge in code_graph.edges() {
            let rel_type = edge.edge_type.rel_type();
            let cypher = format!(
                "MATCH (source:CodeNode {{id: $from}}), (target:CodeNode {{id: $to}})
                 MERGE (source)-[rel:{rel_type}]->(target)
                 SET rel.project_id = $project_id"
            );

            txn.run(
                query(&cypher)
                    .param("from", edge.from.clone())
                    .param("to", edge.to.clone())
                    .param("project_id", project_id.to_string()),
            )
            .await
            .with_context(|| {
                format!(
                    "Failed to upsert edge {} -> {} ({rel_type})",
                    edge.from, edge.to
                )
            })?;
        }

        txn.commit()
            .await
            .context("Failed to commit Neo4j transaction")
    }

    pub async fn get_stats(&self, project_id: &str) -> Result<GraphStats> {
        // Get node count by type
        let node_count_query = "
            MATCH (n:CodeNode {project_id: $project_id})
            RETURN n.node_type as type, count(n) as count
        ";

        let mut result = self
            .graph
            .execute(query(node_count_query).param("project_id", project_id.to_string()))
            .await
            .context("Failed to get node statistics")?;

        let mut node_counts = std::collections::HashMap::new();
        let mut total_nodes = 0;

        while let Some(row) = result.next().await? {
            let node_type: String = row.get("type").unwrap_or_default();
            let count: i64 = row.get("count").unwrap_or(0);
            node_counts.insert(node_type, count as usize);
            total_nodes += count as usize;
        }

        // Get edge count by type
        let edge_count_query = "
            MATCH (source:CodeNode {project_id: $project_id})-[r]->(target:CodeNode)
            RETURN type(r) as type, count(r) as count
        ";

        let mut result = self
            .graph
            .execute(query(edge_count_query).param("project_id", project_id.to_string()))
            .await
            .context("Failed to get edge statistics")?;

        let mut edge_counts = std::collections::HashMap::new();
        let mut total_edges = 0;

        while let Some(row) = result.next().await? {
            let edge_type: String = row.get("type").unwrap_or_default();
            let count: i64 = row.get("count").unwrap_or(0);
            edge_counts.insert(edge_type, count as usize);
            total_edges += count as usize;
        }

        // Get file count
        let file_count_query = "
            MATCH (n:CodeNode {project_id: $project_id})
            RETURN count(DISTINCT n.file) as count
        ";

        let mut result = self
            .graph
            .execute(query(file_count_query).param("project_id", project_id.to_string()))
            .await
            .context("Failed to get file count")?;

        let file_count = if let Some(row) = result.next().await? {
            row.get::<i64>("count").unwrap_or(0) as usize
        } else {
            0
        };

        Ok(GraphStats {
            project_id: project_id.to_string(),
            total_nodes,
            total_edges,
            file_count,
            node_counts,
            edge_counts,
        })
    }
}

#[derive(Debug)]
pub struct GraphStats {
    pub project_id: String,
    pub total_nodes: usize,
    pub total_edges: usize,
    pub file_count: usize,
    pub node_counts: std::collections::HashMap<String, usize>,
    pub edge_counts: std::collections::HashMap<String, usize>,
}

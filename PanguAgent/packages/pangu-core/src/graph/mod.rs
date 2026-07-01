/// 图计算模块 (LangGraph风格)
/// 有状态图计算，支持循环、条件分支
/// 图节点
/// 图边
/// 图结构
/// 图执行器
        // TODO: 实现图遍历和执行

use std::collections::HashMap;
use serde::{Deserialize, Serialize};
use serde_json::Value;
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct GraphNode {
    pub id: String,
    pub name: String,
    pub r#type: NodeType,
    pub edges: Vec<String>,
    pub data: Value,
}
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub enum NodeType {
    Start,
    End,
    Action,
    Condition,
    Loop,
    Custom(String),
}
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct GraphEdge {
    pub from: String,
    pub to: String,
    pub condition: Option<String>,
}
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Graph {
    pub id: String,
    pub name: String,
    pub nodes: Vec<GraphNode>,
    pub edges: Vec<GraphEdge>,
    pub start_node: String,
    pub state: GraphState,
}
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct GraphState {
    pub values: HashMap<String, Value>,
    pub current_node: Option<String>,
    pub completed: bool,
    pub error: Option<String>,
}
pub struct GraphExecutor {
    pub graphs: HashMap<String, Graph>,
}
impl GraphExecutor {
    pub fn new() -> Self {
        Self { graphs: HashMap::new() }
    }
    pub fn create_graph(&mut self, graph: Graph) {
        self.graphs.insert(graph.id.clone(), graph);
    }
    pub fn execute(&mut self, graph_id: &str, initial_state: Value) -> PgResult<Value> {
        Ok(serde_json::json!({"status": "completed", "result": initial_state}))
    }
    pub fn get_graph(&self, id: &str) -> Option<&Graph> {
        self.graphs.get(id)
    }
}
impl Default for GraphExecutor { fn default() -> Self { Self::new() } }
#[derive(Debug, thiserror::Error)]
pub enum GraphError {
    #[error("Graph not found: {0}")]
    NotFound(String),
    #[error("Cycle detected in graph")]
    CycleDetected,
    #[error("Execution failed: {0}")]
    ExecutionFailed(String),
}
pub type PgResult<T> = std::result::Result<T, GraphError>;
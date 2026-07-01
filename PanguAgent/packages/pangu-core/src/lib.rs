//! PanguCore - 盘古Agent 核心引擎
//!
//! 整合全球主流Agent框架的核心功能：
//! - LangChain: Chain/Sequential/Parallel执行
//! - AutoGen: 多Agent对话协作
//! - CrewAI: 角色化Agent团队
//! - Open Interpreter: 代码执行沙箱
//! - LangGraph: 有状态图计算
//! - MetaGPT: 多角色SOP工作流
//! - AutoGPT: 自主目标达成
//! - BabyAGI: 任务优先级队列
//! - ChatDev: 虚拟软件开发公司
//! - Phidata: 数据管道Agent

pub mod planner;
pub mod executor;
pub mod memory;
pub mod tools;
pub mod router;
pub mod sandbox;
pub mod transport;
pub mod multi_agent;
pub mod skills;
pub mod skill_tiers;
pub mod skill_updater;
pub mod skill_optimizer;
pub mod skill_team;
pub mod chain;
pub mod graph;
pub mod workflow;
pub mod embedding;
pub mod vector_store;
pub mod llm_adapter;
pub mod messenger;
pub mod language;
pub mod i18n;
pub mod translation;
pub mod knowledge_base;
pub mod communication;
pub mod platform;

pub use planner::*;
pub use planner::PgResult as PlannerResult;
pub use executor::*;
pub use executor::PgResult as ExecutorResult;
pub use memory::*;
pub use tools::*;
pub use router::*;
pub use sandbox::*;
pub use transport::*;
pub use multi_agent::*;
pub use skills::*;
pub use skill_tiers::*;
pub use skill_updater::*;
pub use skill_optimizer::*;
pub use skill_team::*;
pub use chain::*;
pub use graph::*;
pub use workflow::*;
pub use embedding::*;
pub use vector_store::*;
pub use llm_adapter::*;
pub use messenger::*;
pub use language::*;
pub use i18n::*;
pub use translation::*;
pub use communication::*;
pub use knowledge_base::*;
pub use platform::*;

/// Agent 主入口结构体
pub struct Agent {
    pub config: AgentConfig,
    pub id: String,
    pub role: AgentRole,
}

#[derive(Debug, Clone)]
pub enum AgentRole {
    Orchestrator,
    Planner,
    Executor,
    Coder,
    Reviewer,
    Researcher,
    Writer,
    Custom(String),
}

#[derive(Debug, Clone)]
pub struct AgentConfig {
    pub default_model: String,
    pub memory_path: String,
    pub tool_timeout_secs: u64,
    pub max_retries: u32,
    pub enable_sandbox: bool,
    pub embedding_model: String,
    pub max_tokens: usize,
    pub language: String,
}

impl Agent {
    pub fn new(config: AgentConfig, id: String, role: AgentRole) -> Self {
        Self { config, id, role }
    }

    pub fn default() -> Self {
        Self::new(
            AgentConfig {
                default_model: "ollama".to_string(),
                memory_path: dirs::cache_dir().unwrap_or_default().join("pangu").to_str().unwrap_or("pangu").to_string(),
                tool_timeout_secs: 60,
                max_retries: 3,
                enable_sandbox: true,
                embedding_model: "bge-m3".to_string(),
                max_tokens: 8192,
                language: "en-US".to_string(),
            },
            "agent-0".to_string(),
            AgentRole::Orchestrator,
        )
    }
}

/// Agent 集群
pub struct AgentCluster {
    pub agents: Vec<Agent>,
    pub communication_protocol: CommunicationProtocol,
}

#[derive(Debug, Clone)]
pub enum CommunicationProtocol {
    MessageQueue,
    SharedMemory,
    EventStream,
}

impl AgentCluster {
    pub fn new(agents: Vec<Agent>) -> Self {
        Self {
            agents,
            communication_protocol: CommunicationProtocol::MessageQueue,
        }
    }

    pub fn add_agent(&mut self, agent: Agent) {
        self.agents.push(agent);
    }

    pub fn remove_agent(&mut self, id: &str) {
        self.agents.retain(|a| a.id != id);
    }
}

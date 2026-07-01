use std::collections::HashMap;
/// 多Agent协作模块
/// 支持AutoGen/CrewAI风格的多Agent对话与协作

use serde::{Deserialize, Serialize};
use crate::llm_adapter::Message;

/// Agent角色
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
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

/// Agent状态
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub enum AgentStatus {
    Idle,
    Busy,
    Error,
    Offline,
}

/// Agent信息
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct AgentInfo {
    pub id: String,
    pub name: String,
    pub role: AgentRole,
    pub status: AgentStatus,
    pub capabilities: Vec<String>,
    pub conversation_history: Vec<Message>,
}

/// 协作模式
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub enum CollaborationMode {
    Sequential,
    Parallel,
    Hierarchical,
    Swarm,
    Custom(String),
}

/// 协作会话
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CollaborationSession {
    pub id: String,
    pub mode: CollaborationMode,
    pub agents: Vec<AgentInfo>,
    pub messages: Vec<CollaborationMessage>,
    pub status: SessionStatus,
    pub created_at: u64,
    pub updated_at: u64,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub enum SessionStatus {
    Running,
    Completed,
    Failed,
    Paused,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CollaborationMessage {
    pub from_agent: String,
    pub to_agent: Option<String>,
    pub content: String,
    pub timestamp: u64,
    pub message_type: MessageType,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub enum MessageType {
    Task,
    Response,
    Question,
    Answer,
    Error,
    Status,
}

/// 协作管理器
pub struct CollaborationManager {
    pub sessions: HashMap<String, CollaborationSession>,
}



impl CollaborationManager {
    pub fn new() -> Self {
        Self { sessions: HashMap::new() }
    }

    pub fn create_session(&mut self, id: String, mode: CollaborationMode, agents: Vec<AgentInfo>) -> CollaborationSession {
        let now = std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).unwrap().as_secs();
        let session = CollaborationSession {
            id: id.clone(),
            mode: mode.clone(),
            agents,
            messages: vec![],
            status: SessionStatus::Running,
            created_at: now,
            updated_at: now,
        };
        self.sessions.insert(id, session.clone());
        session
    }

    pub fn get_session(&self, id: &str) -> Option<&CollaborationSession> {
        self.sessions.get(id)
    }

    pub fn add_message(&mut self, session_id: &str, msg: CollaborationMessage) -> Result<(), String> {
        match self.sessions.get_mut(session_id) {
            Some(session) => {
                session.messages.push(msg);
                session.updated_at = std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).unwrap().as_secs();
                Ok(())
            }
            None => Err(format!("Session not found: {}", session_id)),
        }
    }

    pub fn list_sessions(&self) -> Vec<&CollaborationSession> {
        self.sessions.values().collect()
    }
}

impl Default for CollaborationManager {
    fn default() -> Self { Self::new() }
}





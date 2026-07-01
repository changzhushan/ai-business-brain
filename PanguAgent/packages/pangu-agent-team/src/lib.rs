//! 多子Agent自动化团队
//! 
//! 团队架构：开发部、测试部、文档部
//! 自动学习、任务分发、技能升级

pub mod team;
pub mod agent;
pub mod coordinator;
pub mod department;
pub mod learning;

pub use team::*;
pub use agent::*;
pub use coordinator::*;
pub use department::*;
pub use learning::*;

use serde::{Deserialize, Serialize};
use std::collections::HashMap;
use chrono::Utc;

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub enum AgentRole {
    Architect, Implementer, Tester, Documenter, Reviewer, Deployer, Researcher, Writer, Custom(String),
}
impl std::fmt::Display for AgentRole {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self { AgentRole::Architect => write!(f, "Architect"), AgentRole::Implementer => write!(f, "Implementer"), AgentRole::Tester => write!(f, "Tester"), AgentRole::Documenter => write!(f, "Documenter"), AgentRole::Reviewer => write!(f, "Reviewer"), AgentRole::Deployer => write!(f, "Deployer"), AgentRole::Researcher => write!(f, "Researcher"), AgentRole::Writer => write!(f, "Writer"), AgentRole::Custom(name) => write!(f, "{}", name) }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub enum AgentStatus { Idle, Working, Learning, Error, Offline }

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct AgentInfo {
    pub id: String, pub name: String, pub role: AgentRole, pub status: AgentStatus,
    pub capabilities: Vec<String>, pub skills: Vec<String>, pub confidence: f32,
    pub tasks_completed: u64, pub success_rate: f64,
}
impl AgentInfo {
    pub fn new(id: String, name: String, role: AgentRole, capabilities: Vec<String>) -> Self {
        Self { id, name, role, status: AgentStatus::Idle, capabilities, skills: vec![], confidence: 0.8, tasks_completed: 0, success_rate: 1.0 }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Department {
    pub id: String, pub name: String, pub agents: Vec<String>, pub department_head: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct TeamMessage {
    pub from: String, pub to: String, pub content: String, pub message_type: MessageType,
    pub timestamp: u64, pub priority: MessagePriority,
}
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub enum MessageType { TaskAssignment, StatusUpdate, Question, Answer, Error, Review, Learning }
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub enum MessagePriority { Low, Normal, High, Critical }

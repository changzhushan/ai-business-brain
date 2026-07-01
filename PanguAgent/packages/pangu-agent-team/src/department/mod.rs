//! 部门管理
use crate::{AgentInfo, AgentRole, Department, MessageType, MessagePriority, TeamMessage};
use std::collections::HashMap;

pub struct Dept {
    pub info: Department,
    pub agents: HashMap<String, AgentInfo>,
}

impl Dept {
    pub fn new(id: String, name: String) -> Self {
        Self {
            info: Department { id: id.clone(), name: id.clone(), agents: vec![], department_head: None },
            agents: HashMap::new(),
        }
    }

    pub fn add_agent(&mut self, agent: AgentInfo) {
        self.agents.insert(agent.id.clone(), agent.clone());
        self.info.agents.push(agent.id);
        if self.info.department_head.is_none() {
            self.info.department_head = Some(agent.id.clone());
        }
    }

    pub fn assign_task(&self, task: &str) -> Vec<TeamMessage> {
        self.agents.values().iter().filter(|a| a.status == crate::AgentStatus::Idle)
            .map(|a| TeamMessage {
                from: self.info.id.clone(),
                to: a.id.clone(),
                content: task.to_string(),
                message_type: MessageType::TaskAssignment,
                timestamp: chrono::Utc::now().timestamp() as u64,
                priority: MessagePriority::Normal,
            }).collect()
    }
}

//! 协调器 - 总指挥Agent
use crate::{Agent, AgentInfo, AgentRole, Department, TeamMessage, MessageType, MessagePriority};
use std::collections::HashMap;

pub struct Coordinator {
    pub departments: HashMap<String, Department>,
    pub agents: HashMap<String, Agent>,
    pub message_queue: Vec<TeamMessage>,
}

impl Coordinator {
    pub fn new() -> Self {
        Self {
            departments: HashMap::new(),
            agents: HashMap::new(),
            message_queue: Vec::new(),
        }
    }

    /// 初始化标准团队架构
    pub fn initialize_standard_team(&mut self) {
        // 开发部
        let dev_dept = Department {
            id: "dev".into(), name: "开发部".into(),
            agents: vec![], department_head: None,
        };
        self.departments.insert("dev".into(), dev_dept);

        // 测试部
        let test_dept = Department {
            id: "test".into(), name: "测试部".into(),
            agents: vec![], department_head: None,
        };
        self.departments.insert("test".into(), test_dept);

        // 文档部
        let doc_dept = Department {
            id: "docs".into(), name: "文档部".into(),
            agents: vec![], department_head: None,
        };
        self.departments.insert("docs".into(), doc_dept);
    }

    /// 添加Agent
    pub fn add_agent(&mut self, agent: Agent) {
        self.agents.insert(agent.info.id.clone(), agent);
    }

    /// 分发任务
    pub fn distribute_task(&mut self, task: &str, required_role: &AgentRole) -> Vec<String> {
        let mut assigned = Vec::new();
        for (id, agent) in &self.agents {
            if &agent.info.role == required_role && agent.info.status == crate::AgentStatus::Idle {
                assigned.push(id.clone());
            }
        }
        assigned
    }

    /// 广播消息
    pub fn broadcast(&mut self, content: &str, msg_type: MessageType) {
        for agent in self.agents.values() {
            self.message_queue.push(TeamMessage {
                from: "coordinator".into(),
                to: agent.info.id.clone(),
                content: content.into(),
                message_type: msg_type.clone(),
                timestamp: chrono::Utc::now().timestamp() as u64,
                priority: MessagePriority::Normal,
            });
        }
    }
}

//! 团队管理
use crate::{Agent, Coordinator, LearningEngine, Department, Dept, MessageType, MessagePriority, TeamMessage};
use std::collections::HashMap;

pub struct AgentTeam {
    pub coordinator: Coordinator,
    pub learning_engine: LearningEngine,
    pub departments: HashMap<String, Dept>,
    pub max_parallel_agents: usize,
}

impl AgentTeam {
    pub fn new() -> Self {
        let mut team = Self {
            coordinator: Coordinator::new(),
            learning_engine: LearningEngine::new(),
            departments: HashMap::new(),
            max_parallel_agents: 5,
        };
        team.coordinator.initialize_standard_team();
        team
    }

    /// 添加Agent到指定部门
    pub fn add_agent_to_dept(&mut self, dept_id: &str, agent: Agent) {
        let dept = self.departments.entry(dept_id.to_string()).or_insert_with(|| Dept::new(dept_id.to_string(), dept_id.to_string()));
        dept.add_agent(agent.info.clone());
        self.coordinator.add_agent(agent);
    }

    /// 执行任务分发
    pub fn execute_task(&mut self, task: &str, role: &str) -> Vec<String> {
        let assigned = self.coordinator.distribute_task(task, &crate::AgentRole::Custom(role.to_string()));
        for agent_id in &assigned {
            if let Some(agent) = self.coordinator.agents.get_mut(agent_id) {
                agent.start_working();
            }
        }
        assigned
    }

    /// 完成任务并学习
    pub fn complete_task(&mut self, agent_id: &str, success: bool, skill: &str) {
        if let Some(agent) = self.coordinator.agents.get_mut(agent_id) {
            agent.complete_task(success);
            self.learning_engine.learn_from_completion(agent, skill, success);
        }
    }

    /// 获取团队状态
    pub fn get_status(&self) -> HashMap<String, String> {
        let mut status = HashMap::new();
        status.insert("total_agents".into(), self.coordinator.agents.len().to_string());
        status.insert("idle".into(), self.coordinator.agents.values().filter(|a| a.info.status == crate::AgentStatus::Idle).count().to_string());
        status.insert("working".into(), self.coordinator.agents.values().filter(|a| a.info.status == crate::AgentStatus::Working).count().to_string());
        status
    }
}

impl Default for AgentTeam {
    fn default() -> Self { Self::new() }
}

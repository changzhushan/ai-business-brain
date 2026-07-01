//! 自动学习系统
//! Agent团队自动学习、升级

use crate::{Agent, AgentRole, MessageType, TeamMessage};
use std::collections::HashMap;

pub struct LearningEngine {
    pub learning_log: Vec<LearningRecord>,
    pub skill_database: HashMap<String, f32>,
}

#[derive(Debug, Clone)]
pub struct LearningRecord {
    pub agent_id: String,
    pub skill: String,
    pub confidence: f32,
    pub timestamp: u64,
    pub source: String,
}

impl LearningEngine {
    pub fn new() -> Self {
        Self {
            learning_log: Vec::new(),
            skill_database: HashMap::new(),
        }
    }

    /// 从任务完成中学习
    pub fn learn_from_completion(&mut self, agent: &Agent, skill: &str, success: bool) {
        let confidence = if success { 0.8 } else { 0.3 };
        self.skill_database.insert(skill.to_string(), confidence);
        self.learning_log.push(LearningRecord {
            agent_id: agent.info.id.clone(),
            skill: skill.to_string(),
            confidence,
            timestamp: chrono::Utc::now().timestamp() as u64,
            source: "task_completion".into(),
        });
        agent.learn(skill.to_string(), confidence * 0.1);
    }

    /// 从错误中学习
    pub fn learn_from_error(&mut self, agent: &Agent, error_type: &str, resolution: &str) {
        self.skill_database.insert(error_type.to_string(), 0.6);
        self.learning_log.push(LearningRecord {
            agent_id: agent.info.id.clone(),
            skill: error_type.to_string(),
            confidence: 0.6,
            timestamp: chrono::Utc::now().timestamp() as u64,
            source: "error_learning".into(),
        });
    }

    /// 获取Agent擅长领域
    pub fn get_agent_expertise(&self, agent_id: &str) -> Vec<String> {
        self.learning_log.iter()
            .filter(|r| r.agent_id == agent_id && r.confidence > 0.7)
            .map(|r| r.skill.clone())
            .collect()
    }

    /// 自动分配最适合的Agent
    pub fn assign_best_agent(&self, task: &str, agents: &HashMap<String, Agent>) -> Option<String> {
        let mut best_score = 0.0;
        let mut best_agent = None;
        for (id, agent) in agents {
            let expertise = self.get_agent_expertise(id);
            let score = expertise.iter()
                .filter(|e| task.to_lowercase().contains(e.to_lowercase().as_str()))
                .count() as f32;
            if score > best_score {
                best_score = score;
                best_agent = Some(id.clone());
            }
        }
        best_agent
    }
}

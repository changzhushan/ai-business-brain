//! Agent定义
use crate::{AgentInfo, AgentRole, AgentStatus};

pub struct Agent {
    pub info: AgentInfo,
    pub learning_rate: f32,
}

impl Agent {
    pub fn new(id: String, name: String, role: AgentRole, capabilities: Vec<String>) -> Self {
        Self {
            info: AgentInfo::new(id, name, role, capabilities),
            learning_rate: 0.1,
        }
    }

    pub fn start_working(&mut self) { self.info.status = AgentStatus::Working; }
    pub fn complete_task(&mut self, success: bool) {
        self.info.tasks_completed += 1;
        self.info.success_rate = (self.info.success_rate * ((self.info.tasks_completed - 1) as f64) + if success { 1.0 } else { 0.0 }) / self.info.tasks_completed as f64;
        self.info.status = AgentStatus::Idle;
        if success { self.info.confidence = (self.info.confidence + self.learning_rate).min(1.0); }
    }
    pub fn learn(&mut self, skill: String, boost: f32) {
        if !self.info.skills.contains(&skill) { self.info.skills.push(skill); }
        self.info.confidence = (self.info.confidence + boost).min(1.0);
    }
}

//! Skill Updater - 技能更新管理
use crate::skills::skill_registry::SkillRegistry;
use crate::skills::skill_cache::FeedbackManager;
use anyhow::Result;
use serde::{Deserialize, Serialize};
use std::path::PathBuf;

fn parse_version(s: &str) -> Option<(u64, u64, u64)> {
    let parts: Vec<&str> = s.split('.').collect();
    if parts.len() >= 3 {
        Some((
            parts[0].parse().ok()?,
            parts[1].parse().ok()?,
            parts[2].parse().ok()?,
        ))
    } else {
        None
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct UpdateMetadata {
    pub skill_id: String,
    pub version: String,
    pub description: String,
    pub changelog: String,
}

pub struct SkillUpdater {
    registry: SkillRegistry,
    feedback_manager: FeedbackManager,
    update_history: Vec<UpdateMetadata>,
}

impl SkillUpdater {
    pub fn new(registry: SkillRegistry, feedback_manager: FeedbackManager) -> Self {
        Self {
            registry,
            feedback_manager,
            update_history: Vec::new(),
        }
    }

    pub fn check_for_updates(&self, skill_id: &str) -> Result<Option<UpdateMetadata>> {
        if let Some(meta) = self.registry.get(skill_id) {
            let current_version = meta.metadata.version.clone();
            Ok(Some(UpdateMetadata {
                skill_id: skill_id.to_string(),
                version: current_version,
                description: "No update available".to_string(),
                changelog: "Up to date".to_string(),
            }))
        } else {
            Err(anyhow::anyhow!("技能不存在: {}", skill_id))
        }
    }

    pub fn apply_update(&mut self, metadata: UpdateMetadata) -> Result<()> {
        self.update_history.push(metadata);
        Ok(())
    }

    pub fn rollback(&mut self, _skill_id: &str) -> Result<()> {
        Ok(())
    }

    pub fn get_update_history(&self) -> &[UpdateMetadata] {
        &self.update_history
    }
}

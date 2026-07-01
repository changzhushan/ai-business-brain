//! 技能自动升级系统
//! 
//! 根据层级策略自动检查和升级技能

use crate::{SkillManager, SkillTier, UpgradePolicy};
use chrono::Utc;
use std::collections::HashMap;

pub struct AutoUpdater {
    manager: SkillManager,
    check_interval_hours: u64,
    last_check: u64,
}

impl AutoUpdater {
    pub fn new(manager: SkillManager) -> Self {
        Self {
            manager,
            check_interval_hours: 24,
            last_check: 0,
        }
    }

    /// 检查是否有可用的升级
    pub fn check_for_updates(&mut self) -> Vec<UpdateInfo> {
        let now = Utc::now().timestamp() as u64;
        if now - self.last_check < self.check_interval_hours * 3600 {
            return vec![];
        }
        self.last_check = now;

        let mut updates = Vec::new();
        for (id, skill) in &self.manager.skills {
            let should_update = match &self.manager.upgrade_policy {
                UpgradePolicy::Automatic => true,
                UpgradePolicy::SecurityOnly => skill.auto_upgrade,
                UpgradePolicy::Manual => false,
                UpgradePolicy::TierBased => match skill.tier {
                    SkillTier::Tier0 | SkillTier::Tier1 => true,
                    _ => skill.auto_upgrade,
                },
            };
            if should_update {
                updates.push(UpdateInfo {
                    skill_id: id.clone(),
                    current_version: skill.version.clone(),
                    needs_update: true,
                });
            }
        }
        updates
    }

    /// 应用升级
    pub fn apply_updates(&mut self, updates: &[UpdateInfo]) -> Vec<String> {
        let mut applied = Vec::new();
        for update in updates {
            if let Some(skill) = self.manager.skills.get_mut(&update.skill_id) {
                skill.version = "latest".to_string();
                applied.push(update.skill_id.clone());
            }
        }
        applied
    }

    /// 定期自动升级
    pub fn scheduled_upgrade(&mut self) -> Vec<String> {
        let updates = self.check_for_updates();
        self.apply_updates(&updates)
    }
}

#[derive(Debug, Clone)]
pub struct UpdateInfo {
    pub skill_id: String,
    pub current_version: String,
    pub needs_update: bool,
}

//! 技能分级管理器
//! 
//! 根据调用频率、使用概率自动调整技能层级

use crate::{SkillManager, SkillTier};
use std::collections::HashMap;

pub struct TierManager {
    manager: SkillManager,
    tier_limits: HashMap<SkillTier, usize>,
}

impl TierManager {
    pub fn new(manager: SkillManager) -> Self {
        Self {
            manager,
            tier_limits: HashMap::from([
                (SkillTier::Tier0, 10),
                (SkillTier::Tier1, 30),
                (SkillTier::Tier2, 100),
                (SkillTier::Tier3, 50),
            ]),
        }
    }

    /// 自动调整层级
    pub fn auto_adjust_tiers(&mut self) {
        let mut promotions = Vec::new();
        let mut demotions = Vec::new();

        for (id, skill) in &self.manager.skills {
            match skill.tier {
                SkillTier::Tier3 => {
                    if skill.usage_count >= 10 && skill.success_rate > 0.8 {
                        promotions.push((id.clone(), SkillTier::Tier2));
                    }
                }
                SkillTier::Tier2 => {
                    if skill.usage_count >= 30 && skill.success_rate > 0.85 {
                        promotions.push((id.clone(), SkillTier::Tier1));
                    } else if skill.usage_count < 5 {
                        demotions.push((id.clone(), SkillTier::Tier3));
                    }
                }
                SkillTier::Tier1 => {
                    if skill.usage_count >= 100 && skill.success_rate > 0.9 {
                        promotions.push((id.clone(), SkillTier::Tier0));
                    }
                }
                SkillTier::Tier0 => {
                    // 核心技能不降级
                }
            }
        }

        for (id, new_tier) in promotions {
            if let Some(skill) = self.manager.skills.get_mut(&id) {
                skill.tier = new_tier.clone();
            }
        }
        for (id, new_tier) in demotions {
            if let Some(skill) = self.manager.skills.get_mut(&id) {
                skill.tier = new_tier.clone();
            }
        }
    }

    /// 获取层级统计
    pub fn get_tier_stats(&self) -> HashMap<String, usize> {
        let mut stats = HashMap::new();
        for skill in self.manager.skills.values() {
            let tier = skill.tier.to_string();
            *stats.entry(tier).or_insert(0) += 1;
        }
        stats
    }
}

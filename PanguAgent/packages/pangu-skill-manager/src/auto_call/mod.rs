//! 技能自动调用系统
//! 
//! 基于意图识别和技能匹配的自动调用

use crate::{SkillManager, SkillMeta, SkillTier};
use std::collections::HashMap;

pub struct AutoCaller {
    manager: SkillManager,
    intent_keywords: HashMap<String, Vec<String>>,
}

impl AutoCaller {
    pub fn new(manager: SkillManager) -> Self {
        Self {
            manager,
            intent_keywords: HashMap::new(),
        }
    }

    /// 根据意图自动调用技能
    pub fn call_by_intent(&mut self, intent: &str, context: HashMap<String, String>) -> Vec<String> {
        let recommended = self.manager.recommend_skills(intent, 5);
        let mut called = Vec::new();
        
        for skill in recommended {
            match skill.tier {
                SkillTier::Tier0 => {
                    // 核心技能自动调用
                    called.push(skill.id.clone());
                    self.manager.record_call(&skill.id, true, 0.0, context.clone());
                }
                SkillTier::Tier1 => {
                    // 常用技能：高置信度时自动调用
                    if self.is_high_confidence(intent, skill) {
                        called.push(skill.id.clone());
                        self.manager.record_call(&skill.id, true, 0.0, context.clone());
                    }
                }
                SkillTier::Tier2 | SkillTier::Tier3 => {
                    // 扩展/实验技能：需要明确意图匹配
                    if self.intent_matches(intent, skill) {
                        called.push(skill.id.clone());
                        self.manager.record_call(&skill.id, true, 0.0, context.clone());
                    }
                }
            }
        }
        called
    }

    fn is_high_confidence(&self, intent: &str, skill: &SkillMeta) -> bool {
        let intent_lower = intent.to_lowercase();
        intent_lower.contains(&skill.name.to_lowercase()) ||
        intent_lower.contains(&skill.description.to_lowercase())
    }

    fn intent_matches(&self, intent: &str, skill: &SkillMeta) -> bool {
        let intent_lower = intent.to_lowercase();
        skill.tags.iter().any(|tag| intent_lower.contains(&tag.to_lowercase())) ||
        intent_lower.contains(&skill.name.to_lowercase())
    }

    /// 设置意图关键词索引
    pub fn index_intents(&mut self, intent: &str, keywords: Vec<String>) {
        self.intent_keywords.insert(intent.to_string(), keywords);
    }
}

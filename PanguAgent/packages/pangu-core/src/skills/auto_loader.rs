//! 技能自动加载器
use std::collections::HashMap;
use std::sync::{Arc, RwLock};
use serde::{Deserialize, Serialize};
use super::skill_registry::SkillRegistry;
use super::skill_matcher::{SkillMatcher, MatchRequest, MatchConstraints};
use super::skill_cache::SkillCache;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct AutoLoadConfig {
    pub enabled: bool,
    pub scan_interval_secs: u64,
    pub auto_install: bool,
    pub trusted_sources: Vec<String>,
}

impl Default for AutoLoadConfig {
    fn default() -> Self {
        Self {
            enabled: true,
            scan_interval_secs: 3600,
            auto_install: true,
            trusted_sources: vec!["crates.io".into(), "npm".into(), "github".into()],
        }
    }
}

pub struct AutoLoader {
    pub config: AutoLoadConfig,
    pub registry: Arc<RwLock<SkillRegistry>>,
    pub matcher: SkillMatcher,
    pub cache: Arc<RwLock<SkillCache>>,
}

impl AutoLoader {
    pub fn new(registry: Arc<RwLock<SkillRegistry>>, matcher: SkillMatcher) -> Self {
        Self {
            config: AutoLoadConfig::default(),
            registry: registry.clone(),
            matcher,
            cache: Arc::new(RwLock::new(SkillCache::new(1000, 3600))),
        }
    }

    pub fn scan_and_load(&self, request: &str) -> Vec<String> {
        let constraints = MatchConstraints::default();
        let match_req = MatchRequest {
            intent: request.to_string(),
            context: HashMap::new(),
            constraints,
            preferred_tier: None,
        };
        let skills = self.matcher.match_skills(&match_req);
        skills.into_iter().map(|s| s.skill_id).collect()
    }

    pub fn load_skill(&self, skill_id: &str) -> bool {
        let reg = self.registry.read().unwrap();
        reg.get(skill_id).is_some()
    }
}

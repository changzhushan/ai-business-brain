//! Skill cache module
use std::collections::HashMap;
use std::sync::{Arc, RwLock};
use serde::{Serialize, Deserialize};
use serde_json::Value;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CacheEntry {
    pub skill_id: String,
    pub input_hash: String,
    pub output: Value,
    pub created_at: u64,
    pub expires_at: u64,
    pub hit_count: u32,
}

#[derive(Debug, Clone)]
pub struct SkillCache {
    pub cache: Arc<RwLock<HashMap<String, CacheEntry>>>,
    pub max_size: usize,
    pub default_ttl_secs: u64,
}

impl SkillCache {
    pub fn new(max_size: usize, default_ttl_secs: u64) -> Self {
        Self {
            cache: Arc::new(RwLock::new(HashMap::new())),
            max_size,
            default_ttl_secs,
        }
    }

    pub fn get(&self, skill_id: &str, input_hash: &str) -> Option<Value> {
        let cache = self.cache.read().unwrap();
        let key = format!("{}:{}", skill_id, input_hash);
        cache.get(&key).map(|e| e.output.clone())
    }

    pub fn set(&self, skill_id: &str, input_hash: &str, output: Value) {
        let mut cache = self.cache.write().unwrap();
        if cache.len() >= self.max_size {
            cache.clear();
        }
        let now = std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .unwrap()
            .as_secs();
        let key = format!("{}:{}", skill_id, input_hash);
        cache.insert(key, CacheEntry {
            skill_id: skill_id.to_string(),
            input_hash: input_hash.to_string(),
            output,
            created_at: now,
            expires_at: now + self.default_ttl_secs,
            hit_count: 0,
        });
    }

    pub fn clear_expired(&self) -> usize {
        let mut cache = self.cache.write().unwrap();
        let now = std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .unwrap()
            .as_secs();
        let before = cache.len();
        cache.retain(|_, v| v.expires_at > now);
        before - cache.len()
    }

    pub fn len(&self) -> usize {
        self.cache.read().unwrap().len()
    }
}

/// 反馈统计
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct FeedbackStats {
    pub skill_id: String,
    pub total_calls: u64,
    pub success_rate: f64,
}

/// 反馈学习管理器
pub struct FeedbackManager {
    pub stats: HashMap<String, FeedbackStats>,
}

impl FeedbackManager {
    pub fn new() -> Self {
        Self {
            stats: HashMap::new(),
        }
    }
}

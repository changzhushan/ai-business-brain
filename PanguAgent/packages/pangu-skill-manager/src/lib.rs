//! 技能管理器主模块
//! 
//! 技能自动调用、分级管理、自动升级方案
//! 
//! 技能调用级别划分：
//! Tier 0 (核心) - 每次会话必加载，永不卸载
//! Tier 1 (常用) - 按需加载，空闲时可能卸载
//! Tier 2 (扩展) - 仅在明确请求时加载
//! Tier 3 (实验) - 需手动启用

pub mod registry;
pub mod auto_call;
pub mod tier_manager;
pub mod auto_updater;

use serde::{Deserialize, Serialize};
use std::collections::HashMap;
use chrono::Utc;

/// 技能元数据
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SkillMeta {
    pub id: String,
    pub name: String,
    pub description: String,
    pub version: String,
    pub tier: SkillTier,
    pub category: String,
    pub tags: Vec<String>,
    pub enabled: bool,
    pub usage_count: u64,
    pub success_rate: f64,
    pub avg_execution_time_ms: f64,
    pub last_called_at: Option<u64>,
    pub auto_upgrade: bool,
    pub min_version: String,
}

/// 技能层级
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub enum SkillTier {
    Tier0,
    Tier1,
    Tier2,
    Tier3,
}

impl std::fmt::Display for SkillTier {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            SkillTier::Tier0 => write!(f, "Tier0-Core"),
            SkillTier::Tier1 => write!(f, "Tier1-Common"),
            SkillTier::Tier2 => write!(f, "Tier2-Extended"),
            SkillTier::Tier3 => write!(f, "Tier3-Experimental"),
        }
    }
}

/// 调用记录
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CallRecord {
    pub skill_id: String,
    pub timestamp: u64,
    pub success: bool,
    pub execution_time_ms: f64,
    pub context: HashMap<String, String>,
}

/// 升级策略
#[derive(Debug, Clone, Serialize, Deserialize)]
pub enum UpgradePolicy {
    Automatic,           // 自动升级到最新
    SecurityOnly,        // 仅安全补丁
    Manual,              // 手动确认
    TierBased,           // 按层级决定（核心自动，实验手动）
}

impl Default for UpgradePolicy {
    fn default() -> Self { UpgradePolicy::TierBased }
}

/// 技能管理器
#[derive(Default)]
pub struct SkillManager {
    pub skills: HashMap<String, SkillMeta>,
    pub call_records: Vec<CallRecord>,
    pub upgrade_policy: UpgradePolicy,
    pub auto_scan_dirs: Vec<String>,
}

impl SkillManager {
    pub fn new(auto_scan_dirs: Vec<String>) -> Self {
        Self {
            skills: HashMap::new(),
            call_records: Vec::new(),
            upgrade_policy: UpgradePolicy::default(),
            auto_scan_dirs,
        }
    }

    /// 注册技能
    pub fn register(&mut self, meta: SkillMeta) {
        self.skills.insert(meta.id.clone(), meta);
    }

    /// 记录调用
    pub fn record_call(&mut self, skill_id: &str, success: bool, exec_time_ms: f64, context: HashMap<String, String>) {
        if let Some(skill) = self.skills.get_mut(skill_id) {
            skill.usage_count += 1;
            skill.last_called_at = Some(Utc::now().timestamp() as u64);
            skill.success_rate = (skill.success_rate * (skill.usage_count as f64 - 1.0) + if success { 1.0 } else { 0.0 }) / skill.usage_count as f64;
            skill.avg_execution_time_ms = (skill.avg_execution_time_ms * ((skill.usage_count - 1) as f64) + exec_time_ms) / skill.usage_count as f64;
        }
        self.call_records.push(CallRecord {
            skill_id: skill_id.to_string(),
            timestamp: Utc::now().timestamp() as u64,
            success,
            execution_time_ms: exec_time_ms,
            context,
        });
    }

    /// 获取按层级分组的技能
    pub fn get_by_tier(&self, tier: &SkillTier) -> Vec<&SkillMeta> {
        self.skills.values().filter(|s| &s.tier == tier && s.enabled).collect()
    }

    /// 按标签搜索
    pub fn search_by_tags(&self, tags: &[String]) -> Vec<&SkillMeta> {
        self.skills.values().filter(|s| s.enabled && tags.iter().any(|t| s.tags.contains(t))).collect()
    }

    /// 获取调用频率最高的技能
    pub fn get_top_skills(&self, n: usize) -> Vec<&SkillMeta> {
        let mut skills: Vec<&SkillMeta> = self.skills.values().filter(|s| s.enabled).collect();
        skills.sort_by(|a, b| b.usage_count.cmp(&a.usage_count));
        skills.into_iter().take(n).collect()
    }

    /// 自动调用推荐
    pub fn recommend_skills(&self, intent: &str, limit: usize) -> Vec<&SkillMeta> {
        let intent_lower = intent.to_lowercase();
        let mut scored: Vec<(&SkillMeta, f64)> = self.skills.values()
            .filter(|s| s.enabled)
            .map(|s| {
                let mut score = 0.0;
                if intent_lower.contains(&s.name.to_lowercase()) { score += 1.0; }
                if intent_lower.contains(&s.description.to_lowercase()) { score += 0.5; }
                for tag in &s.tags {
                    if intent_lower.contains(&tag.to_lowercase()) { score += 0.3; }
                }
                if s.usage_count > 0 { score += (s.usage_count as f64 * 0.01).min(0.2); }
                (s, score)
            })
            .filter(|(_, score)| *score > 0.1)
            .collect();
        scored.sort_by(|a, b| b.1.partial_cmp(&a.1).unwrap_or(std::cmp::Ordering::Equal));
        scored.into_iter().take(limit).map(|(s, _)| s).collect()
    }
}

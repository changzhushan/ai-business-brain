//! 技能分级管理器
//! 负责技能的分级评估、动态调整和生命周期管理

use serde::{Deserialize, Serialize};
use std::collections::HashMap;
use std::fs;
use std::path::PathBuf;
use tracing::{info, debug};
use chrono::{DateTime, Utc};

use super::tier_definitions::*;
use crate::skills::skill_registry::{SkillRegistry, SkillMetadata};

/// 分级管理器
pub struct TierManager {
    registry: SkillRegistry,
    config: TierConfig,
    tier_metadata: HashMap<String, TierMetadata>,
    evaluation_history: Vec<EvaluationHistoryEntry>,
    config_path: PathBuf,
    data_path: PathBuf,
}

/// 评估历史条目
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct EvaluationHistoryEntry {
    pub skill_id: String,
    pub previous_tier: SkillTier,
    pub new_tier: SkillTier,
    pub reason: String,
    pub evaluated_at: DateTime<Utc>,
}

impl TierManager {
    pub fn new(registry: SkillRegistry, config_path: PathBuf, data_path: PathBuf) -> Self {
        let config = Self::load_config(&config_path);
        Self {
            registry,
            config,
            tier_metadata: HashMap::new(),
            evaluation_history: Vec::new(),
            config_path,
            data_path,
        }
    }

    /// 加载配置
    fn load_config(path: &PathBuf) -> TierConfig {
        if path.exists() {
            if let Ok(content) = fs::read_to_string(path) {
                if let Ok(config) = serde_yaml::from_str::<TierConfig>(&content) {
                    info!("已加载分级配置: {:?}", path);
                    return config;
                }
            }
        }
        TierConfig::default()
    }

    /// 保存配置
    fn save_config(&self) -> anyhow::Result<()> {
        let content = serde_yaml::to_string(&self.config)?;
        fs::create_dir_all(self.config_path.parent().unwrap())?;
        fs::write(&self.config_path, content)?;
        Ok(())
    }

    /// 初始化分级系统
    pub fn initialize(&mut self) -> anyhow::Result<()> {
        info!("初始化技能分级系统...");

        // 加载已保存的分级数据
        self.load_tier_data()?;

        // 对未分级的技能进行自动分级
        let skills = self.registry.list_all();
        let ungraded: Vec<&SkillMetadata> = skills.iter()
            .filter(|s| !self.tier_metadata.contains_key(&s.metadata.id))
            .map(|s| &s.metadata)
            .collect();

        if !ungraded.is_empty() {
            info!("对 {} 个未分级技能进行自动分级", ungraded.len());
            for metadata in ungraded {
                if !self.config.exclude_from_auto_grade.contains(&metadata.id) {
                    let evaluation = self.evaluate_tier(metadata);
                    self.assign_tier(&metadata.id, evaluation.recommended_tier, AssignmentSource::Auto);
                }
            }
        }

        // 应用固定分配
        for (skill_id, tier_val) in &self.config.fixed_assignments {
            if let Some(tier) = SkillTier::from_u8(*tier_val) {
                self.assign_tier(skill_id, tier, AssignmentSource::Manual);
            }
        }

        info!("技能分级系统初始化完成");
        Ok(())
    }

    /// 评估技能的推荐层级
    pub fn evaluate_tier(&self, metadata: &SkillMetadata) -> TierEvaluation {
        let factors = &self.config.evaluation_factors;
        let mut factor_scores = HashMap::new();

        // 1. 调用频率评分（基于 usage_count）
        let frequency_score = self.calculate_frequency_score(metadata);
        factor_scores.insert("frequency".to_string(), frequency_score);

        // 2. 使用概率评分（基于 success_rate 和 usage_count）
        let probability_score = self.calculate_probability_score(metadata);
        factor_scores.insert("probability".to_string(), probability_score);

        // 3. 依赖关系评分（依赖越多，层级越高）
        let dependency_score = self.calculate_dependency_score(metadata);
        factor_scores.insert("dependency".to_string(), dependency_score);

        // 4. 资源消耗评分（消耗越低，层级越高）
        let resource_score = self.calculate_resource_score(metadata);
        factor_scores.insert("resource".to_string(), resource_score);

        // 加权总分
        let weighted_score = frequency_score * factors.usage_frequency_weight
            + probability_score * factors.usage_probability_weight
            + dependency_score * factors.dependency_weight
            + resource_score * (1.0 - factors.resource_consumption_weight); // 资源消耗越低越好

        // 确定推荐层级
        let recommended_tier = if weighted_score >= 0.8 {
            SkillTier::Tier0
        } else if weighted_score >= 0.5 {
            SkillTier::Tier1
        } else if weighted_score >= 0.3 {
            SkillTier::Tier2
        } else {
            SkillTier::Tier3
        };

        let confidence = (weighted_score * 100.0).round() / 100.0;

        TierEvaluation {
            skill_id: metadata.id.clone(),
            recommended_tier,
            confidence,
            factor_scores,
            evaluation_reason: format!(
                "综合评分 {:.2}，频率:{:.2}，概率:{:.2}，依赖:{:.2}，资源:{:.2}",
                weighted_score, frequency_score, probability_score, dependency_score, resource_score
            ),
        }
    }

    /// 计算频率评分
    fn calculate_frequency_score(&self, metadata: &SkillMetadata) -> f64 {
        // 0-1 归一化：1000 次调用以上视为高频
        (metadata.usage_count as f64 / 1000.0).min(1.0)
    }

    /// 计算使用概率评分
    fn calculate_probability_score(&self, metadata: &SkillMetadata) -> f64 {
        let success_rate = metadata.success_rate.max(0.0).min(1.0);
        let usage_factor = (metadata.usage_count as f64 / 100.0).min(1.0);
        success_rate * 0.6 + usage_factor * 0.4
    }

    /// 计算依赖关系评分
    fn calculate_dependency_score(&self, metadata: &SkillMetadata) -> f64 {
        // 依赖越多，越可能是核心技能
        (metadata.dependencies.len() as f64 / 10.0).min(1.0)
    }

    /// 计算资源消耗评分
    fn calculate_resource_score(&self, metadata: &SkillMetadata) -> f64 {
        // 平均执行时间越低，资源消耗越少
        // 假设 1000ms 以下为低消耗
        if metadata.avg_execution_time_ms <= 0.0 {
            0.5 // 未知时给中等分
        } else {
            (1.0 - (metadata.avg_execution_time_ms / 1000.0).min(1.0)).max(0.0)
        }
    }

    /// 分配层级
    pub fn assign_tier(&mut self, skill_id: &str, tier: SkillTier, source: AssignmentSource) {
        let now = Utc::now().to_rfc3339();
        let next_due = (Utc::now() + chrono::Duration::days(7)).to_rfc3339();

        let metadata = TierMetadata {
            skill_id: skill_id.to_string(),
            current_tier: tier.clone(),
            assigned_at: now.clone(),
            assigned_by: source.clone(),
            last_evaluation: now,
            next_evaluation_due: next_due,
        };

        self.tier_metadata.insert(skill_id.to_string(), metadata);

        // 更新注册表中的技能层级
        if let Some(reg_skill) = self.registry.get_skill_mut(skill_id) {
            let _ = tier.as_u8();
        }

        info!("技能 {} 已分配到 {:?} (来源: {:?})", skill_id, tier, source);
    }

    /// 自动调整层级（基于使用数据）
    pub fn auto_adjust_tiers(&mut self) -> Vec<EvaluationHistoryEntry> {
        let mut adjustments = Vec::new();

        let skill_ids: Vec<_> = self.tier_metadata.keys().cloned().collect();
        for skill_id in &skill_ids {
            let meta = self.tier_metadata.get(skill_id).unwrap();
            // 检查是否需要重新评估
            if meta.next_evaluation_due.is_empty() {
                continue;
            }

            // 简化：总是重新评估
            let skills = self.registry.list_all();
            if let Some(reg_skill) = skills.iter().find(|s| s.metadata.id == *skill_id) {
                let evaluation = self.evaluate_tier(&reg_skill.metadata);

                if evaluation.recommended_tier != meta.current_tier {
                    let old_tier = meta.current_tier.clone();
                    self.assign_tier(skill_id, evaluation.recommended_tier.clone(), AssignmentSource::Auto);

                    adjustments.push(EvaluationHistoryEntry {
                        skill_id: skill_id.clone(),
                        previous_tier: old_tier.clone(),
                        new_tier: evaluation.recommended_tier.clone(),
                        reason: evaluation.evaluation_reason.clone(),
                        evaluated_at: Utc::now(),
                    });

                    info!("技能 {} 层级调整: {:?} -> {:?}", skill_id, old_tier, evaluation.recommended_tier);
                }
            }
        }

        if !adjustments.is_empty() {
            self.evaluation_history.extend(adjustments.clone());
        }

        adjustments
    }

    /// 获取技能的当前层级
    pub fn get_tier(&self, skill_id: &str) -> Option<&SkillTier> {
        self.tier_metadata.get(skill_id).map(|m| &m.current_tier)
    }

    /// 获取指定层级的所有技能
    pub fn get_skills_in_tier(&self, tier: SkillTier) -> Vec<String> {
        self.tier_metadata.iter()
            .filter(|(_, m)| m.current_tier == tier)
            .map(|(id, _)| id.clone())
            .collect()
    }

    /// 获取分级统计
    pub fn get_tier_stats(&self) -> HashMap<String, usize> {
        let mut stats = HashMap::new();
        stats.insert("Tier0".to_string(), self.get_skills_in_tier(SkillTier::Tier0).len());
        stats.insert("Tier1".to_string(), self.get_skills_in_tier(SkillTier::Tier1).len());
        stats.insert("Tier2".to_string(), self.get_skills_in_tier(SkillTier::Tier2).len());
        stats.insert("Tier3".to_string(), self.get_skills_in_tier(SkillTier::Tier3).len());
        stats
    }

    /// 保存分级数据
    pub fn save_data(&self) -> anyhow::Result<()> {
        let data = serde_json::json!({
            "tier_metadata": self.tier_metadata,
            "evaluation_history": self.evaluation_history,
            "saved_at": Utc::now().to_rfc3339(),
        });

        fs::create_dir_all(self.data_path.parent().unwrap())?;
        fs::write(&self.data_path, serde_json::to_string_pretty(&data)?)?;
        Ok(())
    }

    /// 加载分级数据
    fn load_tier_data(&mut self) -> anyhow::Result<()> {
        if self.data_path.exists() {
            let content = fs::read_to_string(&self.data_path)?;
            let data: serde_json::Value = serde_json::from_str(&content)?;

            if let Some(meta_map) = data.get("tier_metadata").and_then(|v| v.as_object()) {
                for (key, value) in meta_map {
                    if let Ok(metadata) = serde_json::from_value(value.clone()) {
                        self.tier_metadata.insert(key.clone(), metadata);
                    }
                }
            }

            if let Some(history_arr) = data.get("evaluation_history").and_then(|v| v.as_array()) {
                for entry in history_arr {
                    if let Ok(eval) = serde_json::from_value(entry.clone()) {
                        self.evaluation_history.push(eval);
                    }
                }
            }

            info!("已加载 {} 条分级记录，{} 条评估历史", self.tier_metadata.len(), self.evaluation_history.len());
        }
        Ok(())
    }

    /// 获取配置
    pub fn get_config(&self) -> &TierConfig {
        &self.config
    }

    /// 修改配置
    pub fn update_config<F: FnOnce(&mut TierConfig)>(&mut self, updater: F) {
        updater(&mut self.config);
        let _ = self.save_config();
    }
}

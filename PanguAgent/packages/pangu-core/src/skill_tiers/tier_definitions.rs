//! 技能分级定义
//! 定义四个层级的技能分类标准

use serde::{Deserialize, Serialize};
use std::collections::HashMap;

/// 技能层级枚举
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub enum SkillTier {
    /// Tier 0: 核心技能 - 高频使用，始终加载
    Tier0,
    /// Tier 1: 常用技能 - 中频使用，按需加载
    Tier1,
    /// Tier 2: 扩展技能 - 低频使用，触发加载
    Tier2,
    /// Tier 3: 实验技能 - 测试阶段，手动启用
    Tier3,
}

impl SkillTier {
    pub fn as_u8(&self) -> u8 {
        match self {
            SkillTier::Tier0 => 0,
            SkillTier::Tier1 => 1,
            SkillTier::Tier2 => 2,
            SkillTier::Tier3 => 3,
        }
    }

    pub fn from_u8(val: u8) -> Option<Self> {
        match val {
            0 => Some(SkillTier::Tier0),
            1 => Some(SkillTier::Tier1),
            2 => Some(SkillTier::Tier2),
            3 => Some(SkillTier::Tier3),
            _ => None,
        }
    }

    pub fn name(&self) -> &'static str {
        match self {
            SkillTier::Tier0 => "核心技能",
            SkillTier::Tier1 => "常用技能",
            SkillTier::Tier2 => "扩展技能",
            SkillTier::Tier3 => "实验技能",
        }
    }

    pub fn description(&self) -> &'static str {
        match self {
            SkillTier::Tier0 => "高频使用的核心功能，系统启动时自动加载，永不卸载",
            SkillTier::Tier1 => "日常常用的辅助功能，按需加载，空闲时可能卸载",
            SkillTier::Tier2 => "特定场景使用的扩展功能，仅在明确请求时加载",
            SkillTier::Tier3 => "测试阶段的实验性功能，需手动启用",
        }
    }
}

impl std::fmt::Display for SkillTier {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "Tier {} ({})", self.as_u8(), self.name())
    }
}

/// 分级评估因子权重
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct TierEvaluationFactors {
    /// 调用频率权重（0-1）
    pub usage_frequency_weight: f64,
    /// 使用概率权重（0-1）
    pub usage_probability_weight: f64,
    /// 依赖关系权重（0-1）
    pub dependency_weight: f64,
    /// 资源消耗权重（0-1）
    pub resource_consumption_weight: f64,
}

impl Default for TierEvaluationFactors {
    fn default() -> Self {
        Self {
            usage_frequency_weight: 0.35,
            usage_probability_weight: 0.25,
            dependency_weight: 0.20,
            resource_consumption_weight: 0.20,
        }
    }
}

/// 分级评估结果
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct TierEvaluation {
    pub skill_id: String,
    pub recommended_tier: SkillTier,
    pub confidence: f64,
    pub factor_scores: HashMap<String, f64>,
    pub evaluation_reason: String,
}

/// 分级配置文件
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct TierConfig {
    /// 每个层级的技能数量上限
    pub max_skills_per_tier: HashMap<u8, usize>,
    /// 自动分级阈值
    pub auto_grade_threshold: f64,
    /// 评估因子权重
    pub evaluation_factors: TierEvaluationFactors,
    /// 固定分配到某层级的技能列表
    pub fixed_assignments: HashMap<String, u8>,
    /// 禁止自动分级的技能列表
    pub exclude_from_auto_grade: Vec<String>,
}

impl Default for TierConfig {
    fn default() -> Self {
        Self {
            max_skills_per_tier: [
                (0, 10),
                (1, 30),
                (2, 100),
                (3, 50),
            ].iter().cloned().collect(),
            auto_grade_threshold: 0.5,
            evaluation_factors: TierEvaluationFactors::default(),
            fixed_assignments: HashMap::new(),
            exclude_from_auto_grade: vec![],
        }
    }
}

/// 技能分级元数据
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct TierMetadata {
    pub skill_id: String,
    pub current_tier: SkillTier,
    pub assigned_at: String,
    pub assigned_by: AssignmentSource,
    pub last_evaluation: String,
    pub next_evaluation_due: String,
}

/// 分配来源
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub enum AssignmentSource {
    /// 系统自动分配
    Auto,
    /// 用户手动分配
    Manual,
    /// 升级流程分配
    Upgrade,
    /// 降级流程分配
    Downgrade,
}

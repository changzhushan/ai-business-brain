//! 记忆系统主模块
//! 
//! 三级记忆架构：短期(L1) / 长期(L2) / 经验(L3)
//! 混合存储：SQLite + Markdown文件
//! 
//! 特性：
//! - 跨会话记忆持久化
//! - 语义搜索支持
//! - 自动衰减与晋升机制
//! - 噪声过滤

pub mod short_term;
pub mod long_term;
pub mod experience;
pub mod semantic;

use serde::{Deserialize, Serialize};
use std::collections::HashMap;
use chrono::Utc;

/// 记忆类别
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub enum MemoryCategory {
    Profile,
    Preferences,
    Entities,
    Events,
    Cases,
    Patterns,
    Custom(String),
}

impl std::fmt::Display for MemoryCategory {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            MemoryCategory::Profile => write!(f, "profile"),
            MemoryCategory::Preferences => write!(f, "preferences"),
            MemoryCategory::Entities => write!(f, "entities"),
            MemoryCategory::Events => write!(f, "events"),
            MemoryCategory::Cases => write!(f, "cases"),
            MemoryCategory::Patterns => write!(f, "patterns"),
            MemoryCategory::Custom(name) => write!(f, "{}", name),
        }
    }
}

/// 记忆层级
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub enum MemoryTier {
    Core,         // MEMORY.md - 永久
    Working,      // 活跃工作区 - 7天
    Peripheral,   // 临时 - 14天
    Skill,        // 已晋升为技能
}

impl std::fmt::Display for MemoryTier {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            MemoryTier::Core => write!(f, "core"),
            MemoryTier::Working => write!(f, "working"),
            MemoryTier::Peripheral => write!(f, "peripheral"),
            MemoryTier::Skill => write!(f, "skill"),
        }
    }
}

/// 记忆条目
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct MemoryEntry {
    pub id: String,
    pub content: String,
    pub category: MemoryCategory,
    pub tier: MemoryTier,
    pub tags: Vec<String>,
    pub confidence: f32,
    pub created_at: u64,
    pub updated_at: u64,
    pub access_count: u32,
    pub source: String,
    pub session_id: Option<String>,
}

impl MemoryEntry {
    pub fn new(content: impl Into<String>, category: MemoryCategory, source: impl Into<String>) -> Self {
        let now = Utc::now().timestamp() as u64;
        Self {
            id: uuid::Uuid::new_v4().to_string(),
            content: content.into(),
            category,
            tier: MemoryTier::Peripheral,
            tags: vec![],
            confidence: 0.5,
            created_at: now,
            updated_at: now,
            access_count: 0,
            source: source.into(),
            session_id: None,
        }
    }

    pub fn record_access(&mut self) {
        self.access_count += 1;
        self.updated_at = Utc::now().timestamp() as u64;
        if self.access_count >= 3 && self.tier == MemoryTier::Peripheral {
            self.tier = MemoryTier::Working;
            self.confidence = (self.confidence + 0.1).min(1.0);
        }
    }
}

/// 记忆管理器
#[derive(Default)]
pub struct MemoryManager {
    pub short_term: short_term::ShortTermMemory,
    pub long_term: long_term::LongTermMemory,
    pub experience: experience::ExperienceMemory,
    pub semantic: semantic::SemanticMemory,
}

impl MemoryManager {
    pub fn new(storage_root: &str) -> Self {
        Self {
            short_term: short_term::ShortTermMemory::new(),
            long_term: long_term::LongTermMemory::new(storage_root),
            experience: experience::ExperienceMemory::new(),
            semantic: semantic::SemanticMemory::new(storage_root),
        }
    }

    /// 添加记忆条目
    pub fn add(&mut self, entry: MemoryEntry) {
        self.long_term.add(entry.clone());
        self.short_term.add(entry.content.clone(), entry.source.clone());
    }

    /// 语义搜索记忆
    pub fn search(&self, query: &str, limit: usize) -> Vec<MemoryEntry> {
        let mut results = self.semantic.search(query, limit);
        results.extend(self.long_term.search_by_content(query, limit));
        results.sort_by(|a, b| b.confidence.partial_cmp(&a.confidence).unwrap_or(std::cmp::Ordering::Equal));
        results.into_iter().take(limit).collect()
    }

    /// 获取当前会话上下文
    pub fn get_context(&self) -> String {
        self.short_term.get_context()
    }

    /// 每日回顾与晋升
    pub fn daily_review(&mut self) {
        self.long_term.daily_review();
        self.experience.daily_review();
    }

    /// 每周回顾与技能生成
    pub fn weekly_review(&mut self) -> Vec<String> {
        self.long_term.weekly_review()
    }
}

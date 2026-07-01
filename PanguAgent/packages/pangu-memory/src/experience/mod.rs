//! 经验记忆 - 从成功/失败中提取模式
//! 
//! 存储最佳实践、常见错误及解决方案
//! 支持经验复用和模式匹配

use std::collections::VecDeque;
use serde::{Deserialize, Serialize};
use chrono::Utc;
use tracing::info;

use crate::{MemoryEntry, MemoryCategory};

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub enum ExperienceType {
    Success,
    Failure,
    Pattern,
    BestPractice,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ExperienceRecord {
    pub id: String,
    pub title: String,
    pub description: String,
    pub experience_type: ExperienceType,
    pub context: String,
    pub result: String,
    pub confidence: f32,
    pub usage_count: u32,
    pub created_at: u64,
    pub last_used_at: u64,
    pub tags: Vec<String>,
}

impl ExperienceRecord {
    pub fn new(title: impl Into<String>, description: impl Into<String>,
               experience_type: ExperienceType, context: impl Into<String>,
               result: impl Into<String>) -> Self {
        let now = Utc::now().timestamp() as u64;
        Self {
            id: uuid::Uuid::new_v4().to_string(),
            title: title.into(),
            description: description.into(),
            experience_type,
            context: context.into(),
            result: result.into(),
            confidence: 0.5,
            usage_count: 0,
            created_at: now,
            last_used_at: now,
            tags: vec![],
        }
    }

    pub fn record_usage(&mut self) {
        self.usage_count += 1;
        self.last_used_at = Utc::now().timestamp() as u64;
        self.confidence = (self.confidence + 0.05).min(1.0);
    }
}

pub struct ExperienceMemory {
    records: VecDeque<ExperienceRecord>,
    max_size: usize,
    by_type: std::collections::HashMap<ExperienceType, Vec<String>>,
}

impl ExperienceMemory {
    pub fn new() -> Self {
        Self {
            records: VecDeque::with_capacity(1000),
            max_size: 1000,
            by_type: std::collections::HashMap::new(),
        }
    }

    pub fn add(&mut self, record: ExperienceRecord) {
        let typ = record.experience_type.clone();
        self.by_type.entry(typ).or_insert_with(Vec::new).push(record.id.clone());
        self.records.push_back(record);
        while self.records.len() > self.max_size {
            if let removed = self.records.pop_front() {
                // Clean up index
            }
        }
    }

    pub fn get_by_type(&self, typ: &ExperienceType) -> Vec<&ExperienceRecord> {
        self.by_type.get(typ)
            .map(|ids| ids.iter().filter_map(|id| self.records.iter().find(|r| r.id == *id)).collect())
            .unwrap_or_default()
    }

    pub fn get_top_experiences(&self, n: usize) -> Vec<&ExperienceRecord> {
        let mut sorted: Vec<&ExperienceRecord> = self.records.iter().collect();
        sorted.sort_by(|a, b| b.confidence.partial_cmp(&a.confidence).unwrap_or(std::cmp::Ordering::Equal));
        sorted.into_iter().take(n).collect()
    }

    pub fn daily_review(&mut self) {
        let recent: Vec<_> = self.records.iter().filter(|r| {
            let age = Utc::now().timestamp() as u64 - r.created_at;
            age < 7 * 86400 && r.usage_count == 0
        }).cloned().collect();

        for record in recent {
            if record.confidence < 0.3 {
                self.records.retain(|r| r.id != record.id);
                info!("Discarded low-confidence experience: {}", record.title);
            }
        }
    }

    pub fn count(&self) -> usize { self.records.len() }
    pub fn type_stats(&self) -> std::collections::HashMap<String, usize> {
        let mut stats = std::collections::HashMap::new();
        for record in self.records.iter() {
            let typ = record.experience_type.to_string();
            *stats.entry(typ).or_insert(0) += 1;
        }
        stats
    }
}

impl Default for ExperienceMemory {
    fn default() -> Self { Self::new() }
}

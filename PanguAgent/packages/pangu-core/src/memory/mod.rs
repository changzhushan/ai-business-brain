//! 记忆系统模块
//! 三级记忆架构：短期(L1) / 长期(L2) / 经验(L3)

use chrono::Utc;
use rand::Rng;
use serde::{Deserialize, Serialize};
use std::collections::HashMap;

// Vector store types available via crate::vector_store

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Hash)]
pub enum MemoryCategory {
    Task,
    Code,
    Configuration,
    Knowledge,
    Preference,
    Experience,
    Custom(String),
}

impl std::fmt::Display for MemoryCategory {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            MemoryCategory::Task => write!(f, "task"),
            MemoryCategory::Code => write!(f, "code"),
            MemoryCategory::Configuration => write!(f, "configuration"),
            MemoryCategory::Knowledge => write!(f, "knowledge"),
            MemoryCategory::Preference => write!(f, "preference"),
            MemoryCategory::Experience => write!(f, "experience"),
            MemoryCategory::Custom(name) => write!(f, "{}", name),
        }
    }
}

impl MemoryCategory {
    pub fn from_str(s: &str) -> Self {
        match s {
            "task" => MemoryCategory::Task,
            "code" => MemoryCategory::Code,
            "configuration" => MemoryCategory::Configuration,
            "knowledge" => MemoryCategory::Knowledge,
            "preference" => MemoryCategory::Preference,
            "experience" => MemoryCategory::Experience,
            other => MemoryCategory::Custom(other.to_string()),
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct MemoryEntry {
    pub id: String,
    pub content: String,
    pub category: MemoryCategory,
    pub tags: Vec<String>,
    pub embedding: Option<Vec<f32>>,
    pub created_at: u64,
    pub updated_at: u64,
    pub access_count: u32,
    pub importance: f32,
    pub session_id: Option<String>,
    pub source: String,
    pub expires_at: u64,
}

impl MemoryEntry {
    pub fn new(content: impl Into<String>, category: MemoryCategory,
            session_id: Option<String>, source: impl Into<String>) -> Self {
        let now = Utc::now().timestamp() as u64;
        let mut rng = rand::thread_rng();
        let id = format!("mem_{:08x}", rng.gen::<u32>());
        Self {
            id,
            content: content.into(),
            category,
            tags: vec![],
            embedding: None,
            created_at: now,
            updated_at: now,
            access_count: 0,
            importance: 0.5,
            session_id,
            source: source.into(),
            expires_at: 0,
        }
    }

    pub fn expire_in(&mut self, seconds: u64) {
        self.expires_at = Utc::now().timestamp() as u64 + seconds;
    }

    pub fn is_expired(&self) -> bool {
        if self.expires_at == 0 { return false; }
        Utc::now().timestamp() as u64 >= self.expires_at
    }

    pub fn record_access(&mut self) {
        self.access_count += 1;
        self.importance = (self.importance + 0.01).min(1.0);
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct MemoryStats {
    pub total_entries: usize,
    pub by_category: HashMap<String, usize>,
    pub total_storage_size: u64,
    pub session_count: usize,
    pub expired_count: usize,
}

#[derive(Debug, thiserror::Error)]
pub enum MemoryError {
    #[error("Entry not found: {0}")]
    NotFound(String),
    #[error("Storage error: {0}")]
    StorageError(String),
    #[error("Serialization error: {0}")]
    SerializationError(#[from] serde_json::Error),
    #[error("Database error: {0}")]
    DatabaseError(String),
    #[error("File I/O error: {0}")]
    IoError(#[from] std::io::Error),
    #[error("Search error: {0}")]
    SearchError(String),
}

pub type Result<T> = std::result::Result<T, MemoryError>;

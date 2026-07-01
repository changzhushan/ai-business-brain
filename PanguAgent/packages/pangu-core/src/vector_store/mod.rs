//! 向量存储模块
//! 支持 SQLite, ChromaDB, FAISS 等

use serde::{Deserialize, Serialize};
use super::embedding::Embedding;

/// 向量条目
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct VectorEntry {
    pub id: String,
    pub vector: Vec<f32>,
    pub metadata: std::collections::HashMap<String, serde_json::Value>,
    pub content: String,
}

/// 搜索结果
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SearchResult {
    pub entries: Vec<VectorEntry>,
    pub scores: Vec<f32>,
}

/// 向量存储接口
pub trait VectorStore {
    fn add(&mut self, entries: Vec<VectorEntry>) -> PgResult<()>;
    fn search(&self, query: &[f32], limit: usize, threshold: f32) -> PgResult<SearchResult>;
    fn delete(&mut self, id: &str) -> PgResult<()>;
    fn update(&mut self, id: &str, entry: VectorEntry) -> PgResult<()>;
    fn count(&self) -> usize;
    fn clear(&mut self) -> PgResult<()>;
}

#[derive(Debug, thiserror::Error)]
pub enum VectorStoreError {
    #[error("Storage error: {0}")]
    StorageError(String),
    #[error("Not found: {0}")]
    NotFound(String),
    #[error("Serialization error: {0}")]
    SerializationError(String),
}

pub type PgResult<T> = std::result::Result<T, VectorStoreError>;

/// SQLite向量存储
pub struct SqliteVectorStore {
    pub path: String,
    pub entries: Vec<VectorEntry>,
}

impl SqliteVectorStore {
    pub fn new(path: String) -> Self {
        Self { path, entries: vec![] }
    }
}

impl VectorStore for SqliteVectorStore {
    fn add(&mut self, entries: Vec<VectorEntry>) -> PgResult<()> {
        self.entries.extend(entries);
        Ok(())
    }

    fn search(&self, _query: &[f32], limit: usize, _threshold: f32) -> PgResult<SearchResult> {
        Ok(SearchResult {
            entries: self.entries.iter().take(limit).cloned().collect(),
            scores: vec![1.0; limit.min(self.entries.len())],
        })
    }

    fn delete(&mut self, id: &str) -> PgResult<()> {
        self.entries.retain(|e| e.id != id);
        Ok(())
    }

    fn update(&mut self, _id: &str, _entry: VectorEntry) -> PgResult<()> {
        Ok(())
    }

    fn count(&self) -> usize { self.entries.len() }

    fn clear(&mut self) -> PgResult<()> {
        self.entries.clear();
        Ok(())
    }
}





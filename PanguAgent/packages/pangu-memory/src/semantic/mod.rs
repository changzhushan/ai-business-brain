//! 语义记忆 - 向量检索
//! 
//! 基于余弦相似度的文本语义搜索
//! 支持嵌入向量的持久化和增量更新

use std::collections::HashMap;
use std::fs;
use std::path::PathBuf;
use serde::{Deserialize, Serialize};
use tracing::{info, debug};

use crate::MemoryEntry;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SemanticEntry {
    pub id: String,
    pub content: String,
    pub embedding: Vec<f32>,
    pub category: String,
    pub metadata: HashMap<String, String>,
}

pub struct SemanticMemory {
    entries: Vec<SemanticEntry>,
    index: HashMap<String, Vec<String>>,
    storage_path: PathBuf,
}

impl SemanticMemory {
    pub fn new(storage_root: &str) -> Self {
        let storage_path = PathBuf::from(storage_root).join("semantic_index.json");
        if let Some(parent) = storage_path.parent() {
            let _ = fs::create_dir_all(parent);
        }
        Self {
            entries: Vec::new(),
            index: HashMap::new(),
            storage_path,
        }
    }

    pub fn add(&mut self, entry: &MemoryEntry) {
        let embedding = self.compute_embedding(&entry.content);
        let semantic_entry = SemanticEntry {
            id: entry.id.clone(),
            content: entry.content.clone(),
            embedding,
            category: entry.category.to_string(),
            metadata: HashMap::new(),
        };
        let cat = semantic_entry.category.clone();
        self.index.entry(cat).or_insert_with(Vec::new).push(semantic_entry.id.clone());
        self.entries.push(semantic_entry);
        let _ = self.save_index();
    }

    pub fn search(&self, query: &str, limit: usize) -> Vec<MemoryEntry> {
        let query_embedding = self.compute_embedding(query);
        let mut scored: Vec<(f32, &SemanticEntry)> = self.entries.iter()
            .map(|e| (cosine_similarity(&query_embedding, &e.embedding), e))
            .filter(|(score, _)| *score > 0.3)
            .collect();
        scored.sort_by(|a, b| b.0.partial_cmp(&a.0).unwrap_or(std::cmp::Ordering::Equal));
        scored.into_iter().take(limit)
            .map(|(_, e)| MemoryEntry {
                id: e.id.clone(),
                content: e.content.clone(),
                category: crate::MemoryCategory::Custom(e.category.clone()),
                tier: crate::MemoryTier::Working,
                tags: vec![],
                confidence: 1.0,
                created_at: 0,
                updated_at: 0,
                access_count: 0,
                source: "semantic_search".into(),
                session_id: None,
            })
            .collect()
    }

    fn compute_embedding(&self, text: &str) -> Vec<f32> {
        // 简化的词袋模型嵌入
        let words: Vec<&str> = text.to_lowercase().split_whitespace().collect();
        let mut embedding = vec![0.0f32; 64];
        for (i, word) in words.iter().enumerate() {
            let idx = (word.len() + i) % 64;
            embedding[idx] += 1.0;
        }
        // 归一化
        let magnitude: f32 = embedding.iter().map(|x| x * x).sum::<f32>().sqrt();
        if magnitude > 0.0 {
            embedding.iter_mut().for_each(|x| *x /= magnitude);
        }
        embedding
    }

    fn save_index(&self) -> std::io::Result<()> {
        let data = serde_json::json!({
            "entries": self.entries,
            "index": self.index,
        });
        fs::write(&self.storage_path, serde_json::to_string_pretty(&data)?)
    }
}

fn cosine_similarity(a: &[f32], b: &[f32]) -> f32 {
    if a.is_empty() || b.is_empty() { return 0.0; }
    let dot: f32 = a.iter().zip(b.iter()).map(|(x, y)| x * y).sum();
    let mag_a: f32 = a.iter().map(|x| x * x).sum::<f32>().sqrt();
    let mag_b: f32 = b.iter().map(|x| x * x).sum::<f32>().sqrt();
    if mag_a == 0.0 || mag_b == 0.0 { 0.0 } else { dot / (mag_a * mag_b) }
}

impl Default for SemanticMemory {
    fn default() -> Self { Self::new("./data/memory") }
}

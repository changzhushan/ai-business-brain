//! 知识库模块
//! RAG (Retrieval-Augmented Generation) 管道

use serde::{Deserialize, Serialize};
use std::collections::HashMap;
use std::path::PathBuf;

/// 文档片段
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct DocumentChunk {
    pub id: String,
    pub content: String,
    pub metadata: HashMap<String, String>,
    pub embedding: Option<Vec<f32>>,
    pub source_file: Option<PathBuf>,
    pub chunk_index: usize,
}

/// 检索结果
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct RetrievalResult {
    pub chunks: Vec<DocumentChunk>,
    pub scores: Vec<f32>,
    pub total_candidates: usize,
}

/// 知识库配置
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct KnowledgeBaseConfig {
    pub storage_path: PathBuf,
    pub chunk_size: usize,
    pub chunk_overlap: usize,
    pub embedding_dimension: usize,
    pub max_chunks: usize,
}

impl Default for KnowledgeBaseConfig {
    fn default() -> Self {
        Self {
            storage_path: PathBuf::from("./data/knowledge_base"),
            chunk_size: 512,
            chunk_overlap: 64,
            embedding_dimension: 768,
            max_chunks: 100000,
        }
    }
}

/// 知识库
pub struct KnowledgeBase {
    pub config: KnowledgeBaseConfig,
    pub chunks: Vec<DocumentChunk>,
    pub document_count: usize,
}

impl KnowledgeBase {
    pub fn new(config: KnowledgeBaseConfig) -> Self {
        Self {
            config,
            chunks: Vec::new(),
            document_count: 0,
        }
    }

    pub fn ingest_document(&mut self, content: &str, source: Option<PathBuf>) -> Vec<String> {
        let mut chunk_ids = Vec::new();
        let chars: Vec<char> = content.chars().collect();
        let chunk_size = self.config.chunk_size;
        let overlap = self.config.chunk_overlap;
        let mut start = 0;

        while start < chars.len() {
            let end = std::cmp::min(start + chunk_size, chars.len());
            let chunk_text: String = chars[start..end].iter().collect();
            let id = format!("chunk_{}_{}", self.document_count, start);
            let chunk = DocumentChunk {
                id: id.clone(),
                content: chunk_text,
                metadata: HashMap::new(),
                embedding: None,
                source_file: source.clone(),
                chunk_index: chunk_ids.len(),
            };
            self.chunks.push(chunk);
            chunk_ids.push(id);
            start = end - overlap;
            if start >= chars.len() { break; }
        }

        self.document_count += 1;
        chunk_ids
    }

    pub fn search(&self, query_embedding: &[f32], limit: usize) -> RetrievalResult {
        let mut scored: Vec<(usize, f32)> = self.chunks.iter().enumerate()
            .map(|(i, c)| (i, cosine_similarity(c.embedding.as_deref().unwrap_or(&[0.0; 1]), query_embedding)))
            .collect();
        scored.sort_by(|a, b| b.1.partial_cmp(&a.1).unwrap_or(std::cmp::Ordering::Equal));
        let top: Vec<_> = scored.into_iter().take(limit).collect();
        RetrievalResult {
            chunks: top.iter().map(|(i, _)| self.chunks[*i].clone()).collect(),
            scores: top.iter().map(|(_, s)| *s).collect(),
            total_candidates: self.chunks.len(),
        }
    }

    pub fn count_chunks(&self) -> usize { self.chunks.len() }
    pub fn count_documents(&self) -> usize { self.document_count }
}

fn cosine_similarity(a: &[f32], b: &[f32]) -> f32 {
    if a.is_empty() || b.is_empty() { return 0.0; }
    let dot: f32 = a.iter().zip(b.iter()).map(|(x, y)| x * y).sum();
    let mag_a: f32 = a.iter().map(|x| x * x).sum::<f32>().sqrt();
    let mag_b: f32 = b.iter().map(|x| x * x).sum::<f32>().sqrt();
    if mag_a == 0.0 || mag_b == 0.0 { 0.0 } else { dot / (mag_a * mag_b) }
}

impl Default for KnowledgeBase {
    fn default() -> Self { Self::new(KnowledgeBaseConfig::default()) }
}

//! 知识库主模块
//! RAG管道：文档摄入、分块、嵌入、混合搜索、定期维护

pub mod ingestion;
pub mod chunking;
pub mod embedding;
pub mod search;
pub mod maintenance;

use serde::{Deserialize, Serialize};
use std::collections::HashMap;
use std::path::PathBuf;
use chrono::Utc;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct KnowledgeBaseConfig {
    pub storage_path: PathBuf,
    pub chunk_size: usize,
    pub chunk_overlap: usize,
    pub embedding_dimension: usize,
    pub max_chunks: usize,
    pub auto_ingest_dirs: Vec<PathBuf>,
    pub ingest_interval_hours: u64,
}

impl Default for KnowledgeBaseConfig {
    fn default() -> Self {
        Self {
            storage_path: PathBuf::from("./data/knowledge_base"),
            chunk_size: 512,
            chunk_overlap: 64,
            embedding_dimension: 64,
            max_chunks: 100000,
            auto_ingest_dirs: vec![PathBuf::from("./docs")],
            ingest_interval_hours: 24,
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct DocumentChunk {
    pub id: String,
    pub content: String,
    pub source_file: PathBuf,
    pub chunk_index: usize,
    pub embedding: Vec<f32>,
    pub metadata: HashMap<String, String>,
    pub created_at: u64,
    pub last_accessed: u64,
    pub access_count: u32,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct RetrievalResult {
    pub chunks: Vec<DocumentChunk>,
    pub scores: Vec<f32>,
    pub total_candidates: usize,
    pub search_time_ms: u64,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct KnowledgeBaseStatus {
    pub document_count: usize,
    pub chunk_count: usize,
    pub total_size_bytes: u64,
    pub last_ingested: Option<u64>,
    pub last_maintenance: Option<u64>,
}

#[derive(Default)]
pub struct KnowledgeBase {
    pub config: KnowledgeBaseConfig,
    pub chunks: Vec<DocumentChunk>,
    pub document_hashes: HashMap<PathBuf, String>,
    pub status: KnowledgeBaseStatus,
}

impl KnowledgeBase {
    pub fn new(config: KnowledgeBaseConfig) -> Self {
        Self { config, chunks: Vec::new(), document_hashes: HashMap::new(), status: KnowledgeBaseStatus::default() }
    }

    pub fn ingest_document(&mut self, path: &PathBuf) -> anyhow::Result<Vec<String>> {
        let content = std::fs::read_to_string(path)?;
        let hash = format!("{:x}", md5::compute(&content));
        if let Some(existing) = self.document_hashes.get(path) {
            if existing == &hash { return Ok(vec![]); }
        }
        let chunker = chunking::Chunker::new(self.config.chunk_size, self.config.chunk_overlap);
        let chunks = chunker.split(&content, path);
        let mut ids = Vec::new();
        for chunk in chunks {
            self.chunks.push(chunk);
        }
        self.document_hashes.insert(path.clone(), hash);
        self.status.document_count += 1;
        self.status.chunk_count = self.chunks.len();
        self.status.last_ingested = Some(Utc::now().timestamp() as u64);
        Ok(ids)
    }

    pub fn hybrid_search(&self, query: &str, limit: usize) -> RetrievalResult {
        let start = Utc::now().timestamp_millis() as u64;
        let query_emb = embedding::compute_embedding(query, self.config.embedding_dimension);
        let mut scored: Vec<(f32, &DocumentChunk)> = self.chunks.iter()
            .map(|c| (cosine_similarity(&query_emb, &c.embedding), c))
            .filter(|(s, _)| *s > 0.2)
            .collect();
        scored.sort_by(|a, b| b.0.partial_cmp(&a.0).unwrap_or(std::cmp::Ordering::Equal));
        let top = scored.into_iter().take(limit).collect::<Vec<_>>();
        let elapsed = Utc::now().timestamp_millis() as u64 - start;
        RetrievalResult {
            chunks: top.iter().map(|(_, c)| c.clone()).collect(),
            scores: top.iter().map(|(s, _)| *s).collect(),
            total_candidates: self.chunks.len(),
            search_time_ms: elapsed.max(1),
        }
    }

    pub fn get_status(&self) -> KnowledgeBaseStatus { self.status.clone() }
}

fn cosine_similarity(a: &[f32], b: &[f32]) -> f32 {
    if a.is_empty() || b.is_empty() { return 0.0; }
    let dot: f32 = a.iter().zip(b.iter()).map(|(x, y)| x * y).sum();
    let ma: f32 = a.iter().map(|x| x * x).sum::<f32>().sqrt();
    let mb: f32 = b.iter().map(|x| x * x).sum::<f32>().sqrt();
    if ma == 0.0 || mb == 0.0 { 0.0 } else { dot / (ma * mb) }
}

//! 搜索模块
use crate::DocumentChunk;
use std::collections::HashMap;

pub struct SearchResult {
    pub chunks: Vec<DocumentChunk>,
    pub scores: Vec<f32>,
}

pub fn hybrid_search(query: &str, chunks: &[DocumentChunk], limit: usize, embedding_dim: usize) -> SearchResult {
    let query_emb = super::embedding::compute_embedding(query, embedding_dim);
    let mut scored: Vec<(f32, &DocumentChunk)> = chunks.iter()
        .map(|c| (cosine_similarity(&query_emb, &c.embedding), c))
        .filter(|(s, _)| *s > 0.2)
        .collect();
    scored.sort_by(|a, b| b.0.partial_cmp(&a.0).unwrap_or(std::cmp::Ordering::Equal));
    
    let top = scored.into_iter().take(limit).collect::<Vec<_>>();
    SearchResult {
        chunks: top.iter().map(|(_, c)| c.clone()).collect(),
        scores: top.iter().map(|(s, _)| *s).collect(),
    }
}

fn cosine_similarity(a: &[f32], b: &[f32]) -> f32 {
    if a.is_empty() || b.is_empty() { return 0.0; }
    let dot: f32 = a.iter().zip(b.iter()).map(|(x, y)| x * y).sum();
    let ma: f32 = a.iter().map(|x| x * x).sum::<f32>().sqrt();
    let mb: f32 = b.iter().map(|x| x * x).sum::<f32>().sqrt();
    if ma == 0.0 || mb == 0.0 { 0.0 } else { dot / (ma * mb) }
}

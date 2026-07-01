//! 知识库维护模块
//! 定期清理、去重、索引重建

use crate::DocumentChunk;
use std::collections::HashMap;

pub struct MaintenanceResult {
    pub archived: usize,
    pub deduplicated: usize,
    pub rebuilt: bool,
}

pub fn daily_maintenance(chunks: &mut Vec<DocumentChunk>) -> MaintenanceResult {
    let now = chrono::Utc::now().timestamp() as u64;
    let mut archived = 0;
    
    // 移除从未被访问过的低质量片段
    chunks.retain(|c| {
        if c.access_count == 0 && c.content.len() < 20 {
            archived += 1;
            false
        } else {
            true
        }
    });
    
    MaintenanceResult { archived, deduplicated: 0, rebuilt: false }
}

pub fn deduplicate(chunks: &mut Vec<DocumentChunk>) -> usize {
    let mut seen: HashMap<String, usize> = HashMap::new();
    let mut duplicated = 0;
    let mut i = 0;
    while i < chunks.len() {
        let key = format!("{}_{}", chunks[i].source_file.to_string_lossy(), chunks[i].chunk_index);
        if let Some(&first_idx) = seen.get(&key) {
            chunks.swap_remove(i);
            duplicated += 1;
        } else {
            seen.insert(key, i);
            i += 1;
        }
    }
    duplicated
}

pub fn rebuild_index(chunks: &[DocumentChunk]) -> HashMap<String, Vec<usize>> {
    let mut index = HashMap::new();
    for (i, chunk) in chunks.iter().enumerate() {
        for (key, value) in &chunk.metadata {
            index.entry(key.clone()).or_insert_with(Vec::new).push(i);
        }
    }
    index
}

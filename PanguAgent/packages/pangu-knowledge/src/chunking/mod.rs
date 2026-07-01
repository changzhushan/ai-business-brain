//! 文档分块器
use std::collections::HashMap;
use std::path::PathBuf;
use crate::DocumentChunk;

pub struct Chunker {
    chunk_size: usize,
    overlap: usize,
}

impl Chunker {
    pub fn new(chunk_size: usize, overlap: usize) -> Self {
        Self { chunk_size, overlap }
    }

    pub fn split(&self, content: &str, source: &PathBuf) -> Vec<DocumentChunk> {
        let chars: Vec<char> = content.chars().collect();
        let total = chars.len();
        let mut chunks = Vec::new();
        let mut start = 0;

        while start < total {
            let end = std::cmp::min(start + self.chunk_size, total);
            let chunk_text: String = chars[start..end].iter().collect();
            let cut_pos = self.find_smart_cut(&chunk_text, end - start);
            let actual_end = if cut_pos > (end - start) / 2 { start + cut_pos } else { end };
            let final_text: String = chars[start..actual_end].iter().collect();

            if !final_text.trim().is_empty() {
                chunks.push(DocumentChunk {
                    id: format!("{}_chunk_{}", source.file_stem().unwrap_or_default().to_string_lossy(), chunks.len()),
                    content: final_text,
                    source_file: source.clone(),
                    chunk_index: chunks.len(),
                    embedding: vec![],
                    metadata: HashMap::from([
                        ("source".into(), source.to_string_lossy().into()),
                    ]),
                    created_at: 0,
                    last_accessed: 0,
                    access_count: 0,
                });
            }
            start = actual_end - self.overlap;
            if start >= total { break; }
        }
        chunks
    }

    fn find_smart_cut(&self, text: &str, max_pos: usize) -> usize {
        let chars: Vec<char> = text.chars().collect();
        for i in ((max_pos / 2)..chars.len()).rev() {
            let c = chars[i];
            if c == '.' || c == '!' || c == '?' || c == '\n' || c == '\r' || c == '。' || c == '！' || c == '？' {
                return i + 1;
            }
        }
        max_pos
    }
}

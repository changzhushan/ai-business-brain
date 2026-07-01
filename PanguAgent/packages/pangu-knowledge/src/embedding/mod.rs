//! 嵌入计算模块
use std::collections::HashMap;

/// 计算文本的简化嵌入向量（词袋模型 + TF-IDF加权）
pub fn compute_embedding(text: &str, dimension: usize) -> Vec<f32> {
    let words: Vec<&str> = text.to_lowercase().split_whitespace().collect();
    let mut embedding = vec![0.0f32; dimension];
    
    // 词频统计
    let mut freq: HashMap<&str, u32> = HashMap::new();
    for word in &words {
        *freq.entry(*word).or_insert(0) += 1;
    }
    
    // 填充嵌入向量
    for (word, count) in &freq {
        let h = hash_word(word);
        let idx = h % dimension;
        embedding[idx] += (*count as f32).sqrt();
    }
    
    // 归一化
    let magnitude: f32 = embedding.iter().map(|x| x * x).sum::<f32>().sqrt();
    if magnitude > 0.0 {
        embedding.iter_mut().for_each(|x| *x /= magnitude);
    }
    embedding
}

fn hash_word(word: &str) -> u32 {
    let mut hash: u32 = 5381;
    for byte in word.bytes() {
        hash = hash.wrapping_mul(33).wrapping_add(byte as u32);
    }
    hash
}

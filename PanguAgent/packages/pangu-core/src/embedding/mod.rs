//! 嵌入模型模块
//! 文本向量化，支持多种嵌入模型

use serde::{Deserialize, Serialize};

/// 嵌入结果
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct EmbeddingResult {
    pub model: String,
    pub embeddings: Vec<Vec<f32>>,
    pub total_tokens: usize,
}

/// 嵌入接口
pub trait Embedding {
    fn embed(&self, texts: Vec<String>) -> Result<EmbeddingResult>;
    fn embed_query(&self, text: &str) -> Result<Vec<f32>>;
    fn embed_documents(&self, documents: Vec<String>) -> Result<Vec<Vec<f32>>>;
    fn model_name(&self) -> &str;
    fn dimension(&self) -> usize;
}

#[derive(Debug, thiserror::Error)]
pub enum EmbeddingError {
    #[error("API error: {0}")]
    ApiError(String),
    #[error("Invalid input: {0}")]
    InvalidInput(String),
    #[error("Rate limited")]
    RateLimited,
}

pub type Result<T> = std::result::Result<T, EmbeddingError>;

/// 默认嵌入实现
pub struct DefaultEmbedding {
    model: String,
    dimension: usize,
}

impl DefaultEmbedding {
    pub fn new(model: String, dimension: usize) -> Self {
        Self { model, dimension }
    }
}

impl Embedding for DefaultEmbedding {
    fn embed(&self, texts: Vec<String>) -> Result<EmbeddingResult> {
        let embeddings: Vec<Vec<f32>> = texts.iter().map(|_t| {
            vec![0.0f32; self.dimension]
        }).collect();

        Ok(EmbeddingResult {
            model: self.model.clone(),
            embeddings,
            total_tokens: texts.iter().map(|t| t.len()).sum(),
        })
    }

    fn embed_query(&self, _text: &str) -> Result<Vec<f32>> {
        Ok(vec![0.0f32; self.dimension])
    }

    fn embed_documents(&self, documents: Vec<String>) -> Result<Vec<Vec<f32>>> {
        self.embed(documents).map(|r| r.embeddings)
    }

    fn model_name(&self) -> &str { &self.model }
    fn dimension(&self) -> usize { self.dimension }
}




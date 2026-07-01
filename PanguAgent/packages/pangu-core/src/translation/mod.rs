//! 翻译模块
//! 支持在线翻译和本地翻译

use serde::{Deserialize, Serialize};
use super::language::Language;

/// 翻译请求
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct TranslateRequest {
    pub text: String,
    pub source_lang: Language,
    pub target_lang: Language,
    pub model: Option<String>,
}

/// 翻译结果
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct TranslateResult {
    pub translated_text: String,
    pub source_lang: Language,
    pub target_lang: Language,
    pub model: String,
    pub confidence: f32,
}

/// 翻译器接口
pub trait Translator {
    fn translate(&self, request: TranslateRequest) -> Result<TranslateResult>;
    fn detect_language(&self, text: &str) -> Result<Language>;
    fn supported_languages(&self) -> Vec<Language>;
}

#[derive(Debug, thiserror::Error)]
pub enum TranslationError {
    #[error("API error: {0}")]
    ApiError(String),
    #[error("Unsupported language pair")]
    UnsupportedPair,
    #[error("Rate limited")]
    RateLimited,
}

pub type Result<T> = std::result::Result<T, TranslationError>;

/// 默认翻译器
pub struct DefaultTranslator;

impl Translator for DefaultTranslator {
    fn translate(&self, request: TranslateRequest) -> Result<TranslateResult> {
        Ok(TranslateResult {
            translated_text: request.text.clone(),
            source_lang: request.source_lang,
            target_lang: request.target_lang,
            model: "default".to_string(),
            confidence: 1.0,
        })
    }

    fn detect_language(&self, _text: &str) -> Result<Language> {
        Ok(Language::English)
    }

    fn supported_languages(&self) -> Vec<Language> {
        vec![Language::English, Language::ChineseSimplified, Language::Japanese, Language::Korean]
    }
}




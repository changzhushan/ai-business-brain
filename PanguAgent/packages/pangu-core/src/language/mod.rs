//! 多语言支持模块
//! 支持全球30+语种界面翻译和对话

use serde::{Deserialize, Serialize};
use std::collections::HashMap;

/// 支持的语言
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq, Hash)]
pub enum Language {
    ChineseSimplified,
    ChineseTraditional,
    English,
    Japanese,
    Korean,
    French,
    German,
    Spanish,
    Portuguese,
    Russian,
    Arabic,
    Hindi,
    Thai,
    Vietnamese,
    Indonesian,
    Malay,
    Turkish,
    Polish,
    Dutch,
    Italian,
    Swedish,
    Norwegian,
    Danish,
    Finnish,
    Greek,
    Czech,
    Romanian,
    Hungarian,
    Hebrew,
    Persian,
    Ukrainian,
    Custom(String),
}

impl std::fmt::Display for Language {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::ChineseSimplified => write!(f, "zh-CN"),
            Self::ChineseTraditional => write!(f, "zh-TW"),
            Self::English => write!(f, "en-US"),
            Self::Japanese => write!(f, "ja-JP"),
            Self::Korean => write!(f, "ko-KR"),
            Self::French => write!(f, "fr-FR"),
            Self::German => write!(f, "de-DE"),
            Self::Spanish => write!(f, "es-ES"),
            Self::Portuguese => write!(f, "pt-BR"),
            Self::Russian => write!(f, "ru-RU"),
            Self::Arabic => write!(f, "ar-SA"),
            Self::Hindi => write!(f, "hi-IN"),
            Self::Thai => write!(f, "th-TH"),
            Self::Vietnamese => write!(f, "vi-VN"),
            Self::Indonesian => write!(f, "id-ID"),
            Self::Malay => write!(f, "ms-MY"),
            Self::Turkish => write!(f, "tr-TR"),
            Self::Polish => write!(f, "pl-PL"),
            Self::Dutch => write!(f, "nl-NL"),
            Self::Italian => write!(f, "it-IT"),
            Self::Swedish => write!(f, "sv-SE"),
            Self::Norwegian => write!(f, "no-NO"),
            Self::Danish => write!(f, "da-DK"),
            Self::Finnish => write!(f, "fi-FI"),
            Self::Greek => write!(f, "el-GR"),
            Self::Czech => write!(f, "cs-CZ"),
            Self::Romanian => write!(f, "ro-RO"),
            Self::Hungarian => write!(f, "hu-HU"),
            Self::Hebrew => write!(f, "he-IL"),
            Self::Persian => write!(f, "fa-IR"),
            Self::Ukrainian => write!(f, "uk-UA"),
            Self::Custom(code) => write!(f, "{}", code),
        }
    }
}

/// 翻译字典
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct TranslationDict {
    pub translations: HashMap<String, HashMap<String, String>>,
}

impl TranslationDict {
    pub fn new() -> Self {
        Self { translations: HashMap::new() }
    }

    pub fn add_translation(&mut self, key: String, lang: Language, value: String) {
        self.translations.entry(key).or_insert_with(HashMap::new).insert(lang.to_string(), value);
    }

    pub fn translate(&self, key: &str, lang: &Language) -> Option<String> {
        self.translations.get(key).and_then(|dict| dict.get(&lang.to_string())).cloned()
    }

    pub fn add_bulk(&mut self, translations: Vec<(String, Language, String)>) {
        for (key, lang, value) in translations {
            self.add_translation(key, lang, value);
        }
    }
}

/// 语言检测器
pub struct LanguageDetector;

impl LanguageDetector {
    pub fn detect(text: &str) -> Language {
        // 简化的语言检测
        if text.chars().any(|c| (0x4e00..=0x9fff).contains(&(c as u32))) {
            Language::ChineseSimplified
        } else if text.chars().any(|c| (0x3040..=0x309F).contains(&(c as u32)) || (0x30A0..=0x30FF).contains(&(c as u32))) {
            Language::Japanese
        } else if text.chars().any(|c| (0xAC00..=0xD7AF).contains(&(c as u32))) {
            Language::Korean
        } else {
            Language::English
        }
    }
}




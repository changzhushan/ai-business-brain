//! i18n国际化模块
//! 多语言界面支持

use super::language::{Language, TranslationDict};
use std::collections::HashMap;

/// i18n管理器
pub struct I18nManager {
    pub dictionaries: HashMap<Language, TranslationDict>,
    pub current_language: Language,
}

impl I18nManager {
    pub fn new() -> Self {
        Self {
            dictionaries: HashMap::new(),
            current_language: Language::English,
        }
    }

    pub fn set_language(&mut self, lang: Language) {
        self.current_language = lang;
    }

    pub fn get_current_language(&self) -> &Language {
        &self.current_language
    }

    pub fn t(&self, key: &str) -> String {
        if let Some(dict) = self.dictionaries.get(&self.current_language) {
            dict.translate(key, &self.current_language).unwrap_or_else(|| key.to_string())
        } else {
            key.to_string()
        }
    }

    pub fn register_dictionary(&mut self, lang: Language, dict: TranslationDict) {
        self.dictionaries.insert(lang, dict);
    }
}

impl Default for I18nManager { fn default() -> Self { Self::new() } }

/// 预定义翻译键
pub mod keys {
    pub const APP_NAME: &str = "app.name";
    pub const WELCOME: &str = "welcome.message";
    pub const INPUT_PROMPT: &str = "input.prompt";
    pub const PROCESSING: &str = "processing";
    pub const ERROR: &str = "error.generic";
    pub const SUCCESS: &str = "success";
    pub const LOADING: &str = "loading";
    pub const SAVE: &str = "action.save";
    pub const CANCEL: &str = "action.cancel";
    pub const CONFIRM: &str = "action.confirm";
    pub const DELETE: &str = "action.delete";
    pub const EDIT: &str = "action.edit";
    pub const SEARCH: &str = "action.search";
    pub const SETTINGS: &str = "settings.title";
    pub const MODEL: &str = "model.select";
    pub const MEMORY: &str = "memory.title";
    pub const TOOLS: &str = "tools.title";
    pub const PLUGINS: &str = "plugins.title";
}





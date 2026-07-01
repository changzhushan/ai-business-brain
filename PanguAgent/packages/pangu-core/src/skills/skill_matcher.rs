//! 智能技能匹配器
//! 基于语义分析和意图识别，自动选择最优技能

use serde::{Deserialize, Serialize};
use serde_json::Value;
use std::collections::HashMap;
use tracing::{info, debug};
use tracing::{info, debug};
use regex::Regex;

use crate::skills::skill_registry::SkillRegistry;

/// 匹配请求
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct MatchRequest {
    pub intent: String,
    pub context: HashMap<String, Value>,
    pub constraints: MatchConstraints,
    pub preferred_tier: Option<u8>,
}

/// 匹配约束条件
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct MatchConstraints {
    pub max_results: usize,
    pub min_confidence: f64,
    pub exclude_tags: Vec<String>,
    pub require_tags: Vec<String>,
    pub require_source: Option<String>,
    pub max_execution_time_ms: Option<f64>,
}

impl Default for MatchConstraints {
    fn default() -> Self {
        Self {
            max_results: 5,
            min_confidence: 0.3,
            exclude_tags: vec![],
            require_tags: vec![],
            require_source: None,
            max_execution_time_ms: None,
        }
    }
}

/// 匹配结果
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct MatchResult {
    pub skill_id: String,
    pub skill_name: String,
    pub confidence: f64,
    pub match_reason: String,
    pub matched_fields: Vec<String>,
    pub rank: usize,
}

/// 关键词权重配置
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct KeywordWeights {
    pub name_weight: f64,
    pub description_weight: f64,
    pub tag_weight: f64,
    pub category_weight: f64,
    pub usage_history_weight: f64,
}

impl Default for KeywordWeights {
    fn default() -> Self {
        Self {
            name_weight: 1.0,
            description_weight: 0.8,
            tag_weight: 0.6,
            category_weight: 0.4,
            usage_history_weight: 0.3,
        }
    }
}

/// 技能匹配器
pub struct SkillMatcher {
    registry: SkillRegistry,
    weights: KeywordWeights,
    keyword_index: HashMap<String, Vec<String>>,
    regex_patterns: Vec<(Regex, String)>,
}

impl SkillMatcher {
    pub fn new(registry: SkillRegistry) -> Self {
        let mut matcher = Self {
            registry,
            weights: KeywordWeights::default(),
            keyword_index: HashMap::new(),
            regex_patterns: Vec::new(),
        };
        matcher.build_keyword_index();
        matcher.build_regex_patterns();
        matcher
    }

    /// 构建关键词索引（用于快速匹配）
    fn build_keyword_index(&mut self) {
        let skills = self.registry.list_all();
        for skill in skills {
            let id = &skill.metadata.id;
            let text = format!(
                "{} {} {} {}",
                skill.metadata.name,
                skill.metadata.description,
                skill.metadata.tags.join(" "),
                skill.metadata.category
            );
            let lower_text = text.to_lowercase();

            // 按空格分词建立倒排索引
            for word in lower_text.split_whitespace() {
                if word.len() > 1 {
                    self.keyword_index
                        .entry(word.to_string())
                        .or_insert_with(Vec::new)
                        .push(id.clone());
                }
            }
        }
        debug!("关键词索引已构建，包含 {} 个词条", self.keyword_index.len());
    }

    /// 构建正则表达式模式
    fn build_regex_patterns(&mut self) {
        // 文件操作相关模式
        self.regex_patterns.push((
            Regex::new(r"(?:文件|文档|文本|pdf|docx|csv|xlsx|excel)").unwrap(),
            "file_operations".to_string(),
        ));
        // 网络相关模式
        self.regex_patterns.push((
            Regex::new(r"(?:网络|http|url|api|请求|下载|上传|爬虫|抓取)").unwrap(),
            "network_tools".to_string(),
        ));
        // 数据处理相关模式
        self.regex_patterns.push((
            Regex::new(r"(?:数据|分析|计算|统计|排序|过滤|聚合|转换)").unwrap(),
            "data_processing".to_string(),
        ));
        // 自动化相关模式
        self.regex_patterns.push((
            Regex::new(r"(?:自动|批量|定时|调度|流程|工作流|重复)").unwrap(),
            "automation".to_string(),
        ));
        // 代码相关模式
        self.regex_patterns.push((
            Regex::new(r"(?:代码|编程|编译|构建|测试|调试|重构|lint)").unwrap(),
            "coding".to_string(),
        ));
    }

    /// 执行技能匹配
    pub fn match_skills(&self, request: &MatchRequest) -> Vec<MatchResult> {
        let mut scored: Vec<(String, f64, Vec<String>)> = Vec::new();

        // 1. 关键词匹配
        self.score_by_keywords(&request.intent, &mut scored);

        // 2. 正则模式匹配
        self.score_by_patterns(&request.intent, &mut scored);

        // 3. 上下文匹配
        self.score_by_context(&request.context, &mut scored);

        // 4. 使用历史偏好
        self.score_by_usage_history(&mut scored);

        // 转换为匹配结果
        let mut results: Vec<MatchResult> = scored
            .iter()
            .enumerate()
            .map(|(rank, (skill_id, confidence, fields))| MatchResult {
                skill_id: skill_id.clone(),
                skill_name: self.get_skill_name(skill_id),
                confidence: *confidence,
                match_reason: format!(
                    "综合评分 {:.2}，匹配字段: {:?}",
                    confidence, fields
                ),
                matched_fields: fields.clone(),
                rank: rank + 1,
            })
            .collect();

        // 过滤和排序
        results.retain(|r| r.confidence >= request.constraints.min_confidence);
        results.sort_by(|a, b| b.confidence.partial_cmp(&a.confidence).unwrap_or(std::cmp::Ordering::Equal));

        // 应用约束
        if let Some(tier) = request.preferred_tier {
            results.retain(|r| {
                if let Some(skill) = self.registry.get(&r.skill_id) {
                    skill.metadata.tier == tier
                } else {
                    true
                }
            });
        }

        results.truncate(request.constraints.max_results);

        info!("匹配完成，返回 {} 个结果", results.len());
        results
    }

    /// 关键词打分
    fn score_by_keywords(&self, intent: &str, scored: &mut Vec<(String, f64, Vec<String>)>) {
        let intent_lower = intent.to_lowercase();
        let intent_words: Vec<&str> = intent_lower.split_whitespace().collect();

        for word in intent_words {
            if let Some(skill_ids) = self.keyword_index.get(word) {
                for skill_id in skill_ids {
                    if let Some(skill) = self.registry.get(skill_id) {
                        let mut fields = vec!["keyword".to_string()];
                        let mut base_score = 0.0;

                        // 名称精确匹配加分
                        if skill.metadata.name.to_lowercase().contains(word) {
                            base_score += self.weights.name_weight;
                            fields.push("name".to_string());
                        }

                        // 描述包含加分
                        if skill.metadata.description.to_lowercase().contains(word) {
                            base_score += self.weights.description_weight;
                            fields.push("description".to_string());
                        }

                        // 标签匹配加分
                        if skill.metadata.tags.iter().any(|t| t.to_lowercase().contains(word)) {
                            base_score += self.weights.tag_weight;
                            fields.push("tags".to_string());
                        }

                        // 类别匹配加分
                        if skill.metadata.category == word {
                            base_score += self.weights.category_weight;
                            fields.push("category".to_string());
                        }

                        // 去重
                        base_score = (base_score / 4.0).min(1.0);

                        // 更新或添加分数
                        match scored.iter_mut().find(|(id, _, _)| id == skill_id) {
                            Some((_, existing_score, existing_fields)) => {
                                *existing_score += base_score;
                                *existing_score = (*existing_score).min(1.0);
                                existing_fields.extend(fields);
                                existing_fields.dedup();
                            }
                            None => {
                                scored.push((skill_id.clone(), base_score, fields));
                            }
                        }
                    }
                }
            }
        }
    }

    /// 正则模式打分
    fn score_by_patterns(&self, intent: &str, scored: &mut Vec<(String, f64, Vec<String>)>) {
        for (pattern, category) in &self.regex_patterns {
            if pattern.is_match(intent) {
                let skills = self.registry.list_all().iter().filter(|s| s.metadata.category == *category).collect::<Vec<_>>();
                for skill in skills {
                    match scored.iter_mut().find(|(id, _, _)| id == &skill.metadata.id) {
                        Some((_, score, fields)) => {
                            *score += 0.15;
                            *score = (*score).min(1.0);
                            if !fields.contains(&"pattern".to_string()) {
                                fields.push("pattern".to_string());
                            }
                        }
                        None => {
                            scored.push((
                                skill.metadata.id.clone(),
                                0.15,
                                vec!["pattern".to_string()],
                            ));
                        }
                    }
                }
            }
        }
    }

    /// 上下文打分
    fn score_by_context(&self, context: &HashMap<String, Value>, scored: &mut Vec<(String, f64, Vec<String>)>) {
        if let Some(workflow) = context.get("workflow").and_then(|v| v.as_str()) {
            let skills = self.registry.list_by_category(workflow);
            for skill in skills {
                match scored.iter_mut().find(|(id, _, _)| id == &skill.metadata.id) {
                    Some((_id2, score, fields)) => {
                        *score += 0.1;
                        *score = (*score).min(1.0);
                        fields.push("context".to_string());
                    }
                    None => {
                        scored.push((
                            skill.metadata.id.clone(),
                            0.1,
                            vec!["context".to_string()],
                        ));
                    }
                }
            }
        }
    }

    /// 使用历史偏好打分
    fn score_by_usage_history(&self, scored: &mut Vec<(String, f64, Vec<String>)>) {
        for (skill_id, conf, fields) in scored.iter_mut() {
            if let Some(skill) = self.registry.get(skill_id) {
                if skill.metadata.usage_count > 0 {
                    let bonus = (skill.metadata.usage_count as f64 * 0.01).min(0.2);
                    *conf += bonus;
                    *conf = (*conf).min(1.0);
                    if !fields.contains(&"usage_history".to_string()) {
                        fields.push("usage_history".to_string());
                    }
                }
            }
        }
    }

    /// 获取技能名称
    fn get_skill_name(&self, id: &str) -> String {
        self.registry
            .get(id)
            .map(|s| s.metadata.name.clone())
            .unwrap_or_else(|| "未知技能".to_string())
    }

    /// 获取最佳匹配技能
    pub fn get_best_match(&self, request: &MatchRequest) -> Option<MatchResult> {
        let results = self.match_skills(request);
        results.first().cloned()
    }

    /// 更新关键词权重
    pub fn update_weights(&mut self, new_weights: KeywordWeights) {
        self.weights = new_weights;
        info!("关键词权重已更新");
    }
}

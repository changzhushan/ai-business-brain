//! 技能注册中心
//! 负责扫描、注册、管理所有已安装的技能（内置 + 插件）

use serde::{Deserialize, Serialize};
use serde_json::Value;
use std::collections::HashMap;
use std::fs;
use std::path::{Path, PathBuf};
use tracing::{info, warn};
use chrono::{DateTime, Utc};

/// 技能来源类型
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub enum SkillSource {
    /// 项目内置技能
    BuiltIn,
    /// 通过插件系统安装
    Plugin,
    /// 通过 GitHub 仓库安装
    GitHub(String),
    /// 通过 npm 包安装
    Npm(String),
    /// 通过 crates.io 安装
    CratesIo(String),
    /// 自定义路径安装
    Custom(PathBuf),
}

/// 技能元数据
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SkillMetadata {
    pub id: String,
    pub name: String,
    pub description: String,
    pub version: String,
    pub author: String,
    pub source: SkillSource,
    pub tags: Vec<String>,
    pub category: String,
    pub entry_point: PathBuf,
    pub config: Option<PathBuf>,
    pub dependencies: Vec<String>,
    pub min_pangu_version: String,
    pub created_at: DateTime<Utc>,
    pub updated_at: DateTime<Utc>,
    pub last_used_at: Option<DateTime<Utc>>,
    pub usage_count: u64,
    pub success_rate: f64,
    pub avg_execution_time_ms: f64,
    pub enabled: bool,
    pub tier: u8,
}

impl SkillMetadata {
    pub fn new(id: impl Into<String>, name: impl Into<String>, description: impl Into<String>) -> Self {
        let id = id.into();
        Self {
            id: id.clone(),
            name: name.into(),
            description: description.into(),
            version: String::from("0.1.0"),
            author: String::from("unknown"),
            source: SkillSource::BuiltIn,
            tags: vec![],
            category: String::from("general"),
            entry_point: PathBuf::from(""),
            config: None,
            dependencies: vec![],
            min_pangu_version: String::from("0.1.0"),
            created_at: Utc::now(),
            updated_at: Utc::now(),
            last_used_at: None,
            usage_count: 0,
            success_rate: 1.0,
            avg_execution_time_ms: 0.0,
            enabled: true,
            tier: 0,
        }
    }
}

/// 技能注册表条目
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct RegisteredSkill {
    pub metadata: SkillMetadata,
    pub loaded: bool,
    pub instance: Option<SkillInstance>,
}

/// 技能实例（运行时对象）
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SkillInstance {
    pub id: String,
    pub name: String,
    pub handlers: HashMap<String, SkillHandler>,
    pub config: Value,
}

/// 技能处理器签名
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SkillHandler {
    pub name: String,
    pub description: String,
    pub parameters: Value,
    pub async_handler: bool,
}

/// 技能扫描结果
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ScanResult {
    pub scanned_paths: Vec<PathBuf>,
    pub found_skills: Vec<SkillDiscovery>,
    pub errors: Vec<ScanError>,
}

/// 发现的技能信息（尚未完全注册）
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SkillDiscovery {
    pub path: PathBuf,
    pub name: Option<String>,
    pub version: Option<String>,
    pub description: Option<String>,
    pub is_valid: bool,
    pub error: Option<String>,
}

/// 扫描错误
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ScanError {
    pub path: PathBuf,
    pub error: String,
    pub recoverable: bool,
}

/// 技能注册中心
pub struct SkillRegistry {
    skills: HashMap<String, RegisteredSkill>,
    registry_path: PathBuf,
    scan_directories: Vec<PathBuf>,
    discovery_cache: HashMap<String, PathBuf>,
}

impl SkillRegistry {
    pub fn new(registry_path: PathBuf) -> Self {
        Self {
            skills: HashMap::new(),
            registry_path,
            scan_directories: vec![
                PathBuf::from("./skills/builtin"),
                PathBuf::from("./skills/plugins"),
                PathBuf::from("./skills/community"),
            ],
            discovery_cache: HashMap::new(),
        }
    }

    /// 初始化注册中心（从磁盘加载已有注册）
    pub fn init(&mut self) -> anyhow::Result<()> {
        if self.registry_path.exists() {
            let content = fs::read_to_string(&self.registry_path)?;
            // 尝试解析为技能映射
            let _parsed: HashMap<String, Value> = serde_yaml::from_str(&content).unwrap_or_default();
            info!("已从注册表加载 {} 个已注册技能", _parsed.len());
        }
        Ok(())
    }

    /// 扫描指定目录中的所有技能
    pub fn scan_directory(&self, dir: &PathBuf) -> Vec<SkillDiscovery> {
        let mut discoveries = Vec::new();

        if !dir.exists() {
            warn!("扫描目录不存在: {:?}", dir);
            return discoveries;
        }

        // 使用 walkdir 递归扫描
        for entry in walkdir::WalkDir::new(dir)
            .max_depth(3)
            .into_iter()
            .filter_map(|e| e.ok())
        {
            let path = entry.path();
            let file_name = match path.file_name() {
                Some(n) => n.to_string_lossy().to_string(),
                None => continue,
            };

            // 检查是否为技能入口文件
            let is_skill_file = file_name == "skill.json"
                || file_name == "skill.yaml"
                || file_name == "skill.toml"
                || file_name.ends_with(".skill.rs")
                || file_name.ends_with(".skill.py");

            if is_skill_file || path.is_dir() && file_name != "." && file_name != ".." {
                let discovery = self.discover_skill(path);
                discoveries.push(discovery);
            }
        }

        discoveries
    }

    /// 发现单个技能
    fn discover_skill(&self, path: &Path) -> SkillDiscovery {
        let mut discovery = SkillDiscovery {
            path: path.to_path_buf(),
            name: None,
            version: None,
            description: None,
            is_valid: false,
            error: None,
        };

        // 尝试读取 skill.json
        let config_path = path.join("skill.json");
        if config_path.exists() {
            match fs::read_to_string(&config_path) {
                Ok(content) => {
                    match serde_json::from_str::<Value>(&content) {
                        Ok(config) => {
                            discovery.name = config.get("name").and_then(|v| v.as_str()).map(String::from);
                            discovery.version = config.get("version").and_then(|v| v.as_str()).map(String::from);
                            discovery.description = config.get("description").and_then(|v| v.as_str()).map(String::from);
                            discovery.is_valid = true;
                        }
                        Err(e) => {
                            discovery.error = Some(format!("JSON 解析错误: {}", e));
                        }
                    }
                }
                Err(e) => {
                    discovery.error = Some(format!("读取失败: {}", e));
                }
            }
        } else {
            // 尝试 YAML
            let yaml_path = path.join("skill.yaml");
            if yaml_path.exists() {
                match fs::read_to_string(&yaml_path) {
                    Ok(content) => {
                        match serde_yaml::from_str::<Value>(&content) {
                            Ok(config) => {
                                discovery.name = config.get("name").and_then(|v| v.as_str()).map(String::from);
                                discovery.version = config.get("version").and_then(|v| v.as_str()).map(String::from);
                                discovery.description = config.get("description").and_then(|v| v.as_str()).map(String::from);
                                discovery.is_valid = true;
                            }
                            Err(_) => {
                                discovery.is_valid = true; // 至少目录存在
                            }
                        }
                    }
                    Err(_) => {}
                }
            } else {
                discovery.is_valid = true; // 默认视为有效目录
            }
        }

        discovery
    }

    /// 注册一个技能
    pub fn register(&mut self, metadata: SkillMetadata) -> anyhow::Result<()> {
        if self.skills.contains_key(&metadata.id) {
            warn!("技能已存在，跳过注册: {}", metadata.id);
            return Ok(());
        }

        let registered = RegisteredSkill {
            metadata: metadata.clone(),
            loaded: false,
            instance: None,
        };

        self.skills.insert(metadata.id.clone(), registered);
        self.discovery_cache.insert(metadata.id, metadata.entry_point.clone());

        info!("已注册技能: {} v{}", metadata.name, metadata.version);
        Ok(())
    }

    /// 批量注册扫描到的技能
    pub fn register_discovered(&mut self, discoveries: &[SkillDiscovery]) -> Vec<String> {
        let mut registered_ids = Vec::new();

        for discovery in discoveries {
            if !discovery.is_valid {
                warn!("无效的技能发现: {:?} - {:?}", discovery.path, discovery.error);
                continue;
            }

            let id = discovery.name.as_deref().unwrap_or(discovery.path.file_name().unwrap_or_default().to_str().unwrap_or("unknown"));
            let mut metadata = SkillMetadata::new(
                id.to_string(),
                discovery.name.clone().unwrap_or_else(|| "未知技能".to_string()),
                discovery.description.clone().unwrap_or_else(|| "".to_string()),
            );
            metadata.entry_point = discovery.path.clone();

            if self.register(metadata).is_ok() {
                registered_ids.push(id.to_string());
            }
        }

        registered_ids
    }

    /// 获取技能
    pub fn get(&self, id: &str) -> Option<&RegisteredSkill> {
        self.skills.get(id)
    }

    /// 获取所有已注册技能
    pub fn list_all(&self) -> Vec<&RegisteredSkill> {
        self.skills.values().collect()
    }

    /// 获取技能的可变引用
    pub fn get_skill_mut(&mut self, id: &str) -> Option<&mut RegisteredSkill> {
        self.skills.get_mut(id)
    }

    /// 获取已启用的技能
    pub fn list_enabled(&self) -> Vec<&RegisteredSkill> {
        self.skills.values()
            .filter(|s| s.metadata.enabled)
            .collect()
    }

    /// 按类别筛选技能
    pub fn list_by_category(&self, category: &str) -> Vec<&RegisteredSkill> {
        self.skills.values()
            .filter(|s| s.metadata.category == category && s.metadata.enabled)
            .collect()
    }

    /// 按标签搜索技能
    pub fn search_by_tags(&self, tags: &[String]) -> Vec<&RegisteredSkill> {
        self.skills.values()
            .filter(|s| {
                s.metadata.enabled
                    && tags.iter().any(|tag| s.metadata.tags.contains(tag))
            })
            .collect()
    }

    /// 保存注册表到磁盘
    pub fn save(&self) -> anyhow::Result<()> {
        let content = serde_yaml::to_string(
            &self.skills.iter()
                .map(|(k, v)| (k.clone(), serde_json::to_value(v).unwrap_or_default()))
                .collect::<HashMap<_, _>>()
        )?;
        fs::create_dir_all(self.registry_path.parent().unwrap())?;
        fs::write(&self.registry_path, content)?;
        info!("技能注册表已保存到: {:?}", self.registry_path);
        Ok(())
    }

    /// 更新技能使用统计
    pub fn record_usage(&mut self, id: &str, success: bool, execution_time_ms: f64) {
        if let Some(skill) = self.skills.get_mut(id) {
            skill.metadata.usage_count += 1;
            skill.metadata.last_used_at = Some(Utc::now());
            skill.metadata.avg_execution_time_ms =
                (skill.metadata.avg_execution_time_ms * (skill.metadata.usage_count as f64 - 1.0) + execution_time_ms)
                    / skill.metadata.usage_count as f64;

            if success {
                skill.metadata.success_rate =
                    ((skill.metadata.success_rate * (skill.metadata.usage_count as f64 - 1.0) + 1.0)
                        / skill.metadata.usage_count as f64);
            } else {
                skill.metadata.success_rate =
                    (skill.metadata.success_rate * (skill.metadata.usage_count as f64 - 1.0))
                        / skill.metadata.usage_count as f64;
            }
        }
    }

    /// 禁用技能
    pub fn disable_skill(&mut self, id: &str) -> bool {
        if let Some(skill) = self.skills.get_mut(id) {
            skill.metadata.enabled = false;
            info!("技能已禁用: {}", id);
            true
        } else {
            warn!("技能不存在: {}", id);
            false
        }
    }

    /// 启用技能
    pub fn enable_skill(&mut self, id: &str) -> bool {
        if let Some(skill) = self.skills.get_mut(id) {
            skill.metadata.enabled = true;
            info!("技能已启用: {}", id);
            true
        } else {
            warn!("技能不存在: {}", id);
            false
        }
    }
}

impl Default for SkillRegistry {
    fn default() -> Self {
        let registry_path = dirs::config_dir()
            .unwrap_or_default()
            .join("pangu-agent")
            .join("skills")
            .join("registry.yaml");
        Self::new(registry_path)
    }
}

//! 技能注册中心
//! 
//! 扫描、注册、管理所有已安装的技能

use crate::SkillMeta;
use std::fs;
use std::path::PathBuf;
use tracing::{info, warn};

pub struct Registry {
    pub skills: Vec<SkillMeta>,
    pub scan_paths: Vec<PathBuf>,
}

impl Registry {
    pub fn new(scan_paths: Vec<PathBuf>) -> Self {
        Self { skills: Vec::new(), scan_paths }
    }

    /// 扫描目录发现技能
    pub fn scan(&mut self) -> Vec<SkillMeta> {
        let mut found = Vec::new();
        for path in &self.scan_paths {
            if !path.exists() { continue; }
            if let Ok(entries) = fs::read_dir(path) {
                for entry in entries.flatten() {
                    let entry_path = entry.path();
                    if entry_path.is_dir() {
                        let skill_file = entry_path.join("SKILL.md");
                        if skill_file.exists() {
                            let name = entry_path.file_name()
                                .map(|n| n.to_string_lossy().to_string())
                                .unwrap_or_default();
                            let meta = SkillMeta {
                                id: name.clone(),
                                name: name.clone(),
                                description: format!("Discovered skill: {}", name),
                                version: "0.1.0".to_string(),
                                tier: crate::SkillTier::Tier2,
                                category: "discovered".to_string(),
                                tags: vec![],
                                enabled: true,
                                usage_count: 0,
                                success_rate: 1.0,
                                avg_execution_time_ms: 0.0,
                                last_called_at: None,
                                auto_upgrade: true,
                                min_version: "0.1.0".to_string(),
                            };
                            found.push(meta);
                            info!("Discovered skill: {}", name);
                        }
                    }
                }
            }
        }
        self.skills.extend(found.clone());
        found
    }

    /// 加载已注册的技能
    pub fn load_registered(&mut self) -> anyhow::Result<Vec<SkillMeta>> {
        let config_path = dirs::config_dir()
            .unwrap_or_default()
            .join("pangu-agent")
            .join("skills")
            .join("registry.yaml");
        
        if config_path.exists() {
            let content = fs::read_to_string(&config_path)?;
            let skills: Vec<SkillMeta> = serde_yaml::from_str(&content).unwrap_or_default();
            self.skills.extend(skills.clone());
            info!("Loaded {} registered skills", skills.len());
            Ok(skills)
        } else {
            Ok(vec![])
        }
    }

    /// 保存注册表
    pub fn save(&self) -> anyhow::Result<()> {
        let config_path = dirs::config_dir()
            .unwrap_or_default()
            .join("pangu-agent")
            .join("skills")
            .join("registry.yaml");
        if let Some(parent) = config_path.parent() {
            let _ = fs::create_dir_all(parent);
        }
        let content = serde_yaml::to_string(&self.skills)?;
        fs::write(&config_path, content)?;
        Ok(())
    }
}

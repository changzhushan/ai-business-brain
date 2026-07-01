//! Installer module
use anyhow::Result;
use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct InstallHistoryEntry {
    pub skill_id: String,
    pub version: String,
    pub installed_at: u64,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SkillCandidate {
    pub id: String,
    pub name: String,
    pub version: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct InstallResult {
    pub skill_id: String,
    pub success: bool,
    pub message: String,
}

pub struct Installer {
    install_history: Vec<InstallHistoryEntry>,
}

impl Installer {
    pub fn new() -> Self {
        Self {
            install_history: Vec::new(),
        }
    }

    pub fn batch_install(&self, candidates: &[SkillCandidate]) -> Vec<InstallResult> {
        candidates.iter().map(|c| InstallResult {
            skill_id: c.id.clone(),
            success: true,
            message: format!("Installed {}", c.name),
        }).collect()
    }
}

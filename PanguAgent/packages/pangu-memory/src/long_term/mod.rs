//! 长期记忆 - 跨会话持久化
//! 
//! SQLite + Markdown文件混合存储
//! 支持分类查询、内容搜索、时间衰减

use std::collections::{HashMap, VecDeque};
use std::fs;
use std::io::Write;
use std::path::PathBuf;
use chrono::Utc;
use rusqlite::{Connection, Result as SqliteResult};
use serde::{Deserialize, Serialize};
use tracing::{info, debug, warn};

use crate::{MemoryEntry, MemoryCategory, MemoryTier};

#[derive(Debug, thiserror::Error)]
pub enum LongTermError {
    #[error("Database error: {0}")]
    DatabaseError(#[from] rusqlite::Error),
    #[error("IO error: {0}")]
    IoError(#[from] std::io::Error),
    #[error("Serialization error: {0}")]
    SerializationError(#[from] serde_json::Error),
    #[error("Not found: {0}")]
    NotFound(String),
}

pub type Result<T> = std::result::Result<T, LongTermError>;

pub struct LongTermMemory {
    db_path: PathBuf,
    md_path: PathBuf,
    entries: HashMap<String, MemoryEntry>,
    index_by_category: HashMap<String, Vec<String>>,
    index_by_tag: HashMap<String, Vec<String>>,
}

impl LongTermMemory {
    pub fn new(storage_root: &str) -> Self {
        let db_path = PathBuf::from(storage_root).join("memory.db");
        let md_path = PathBuf::from(storage_root).join("memory");
        
        if let Some(parent) = db_path.parent() {
            let _ = fs::create_dir_all(parent);
        }
        if let Some(parent) = md_path.parent() {
            let _ = fs::create_dir_all(parent);
        }

        Self {
            db_path,
            md_path,
            entries: HashMap::new(),
            index_by_category: HashMap::new(),
            index_by_tag: HashMap::new(),
        }
    }

    pub fn add(&mut self, entry: MemoryEntry) {
        let cat = entry.category.to_string();
        self.index_by_category.entry(cat.clone()).or_insert_with(Vec::new).push(entry.id.clone());
        for tag in &entry.tags {
            self.index_by_tag.entry(tag.clone()).or_insert_with(Vec::new).push(entry.id.clone());
        }
        self.entries.insert(entry.id.clone(), entry);
        let _ = self.save_to_sqlite();
    }

    pub fn get(&self, id: &str) -> Result<&MemoryEntry> {
        self.entries.get(id).ok_or(LongTermError::NotFound(id.to_string()))
    }

    pub fn remove(&mut self, id: &str) -> Option<MemoryEntry> {
        if let Some(entry) = self.entries.remove(id) {
            let cat = entry.category.to_string();
            if let Some(ids) = self.index_by_category.get_mut(&cat) {
                ids.retain(|i| i != id);
            }
            Some(entry)
        } else { None }
    }

    pub fn search_by_category(&self, category: &str) -> Vec<&MemoryEntry> {
        self.index_by_category.get(category)
            .map(|ids| ids.iter().filter_map(|id| self.entries.get(id)).collect())
            .unwrap_or_default()
    }

    pub fn search_by_tag(&self, tag: &str) -> Vec<&MemoryEntry> {
        self.index_by_tag.get(tag)
            .map(|ids| ids.iter().filter_map(|id| self.entries.get(id)).collect())
            .unwrap_or_default()
    }

    pub fn search_by_content(&self, query: &str, limit: usize) -> Vec<MemoryEntry> {
        self.entries.values()
            .filter(|e| e.content.to_lowercase().contains(&query.to_lowercase()))
            .cloned()
            .take(limit)
            .collect()
    }

    pub fn get_recent(&self, days: u64) -> Vec<&MemoryEntry> {
        let cutoff = Utc::now().timestamp() as u64 - days * 86400;
        self.entries.values().filter(|e| e.created_at >= cutoff).collect()
    }

    pub fn get_by_tier(&self, tier: &MemoryTier) -> Vec<&MemoryEntry> {
        self.entries.values().filter(|e| &e.tier == tier).collect()
    }

    pub fn daily_review(&mut self) {
        let now = Utc::now().timestamp() as u64;
        for (_id, entry) in self.entries.iter_mut() {
            if entry.tier == MemoryTier::Peripheral {
                let age = now - entry.created_at;
                if age > 7 * 86400 {
                    entry.tier = MemoryTier::Working;
                    debug!("Peripheral memory promoted to Working: {}", entry.id);
                }
            }
        }
    }

    pub fn weekly_review(&mut self) -> Vec<String> {
        let mut promoted = Vec::new();
        let now = Utc::now().timestamp() as u64;

        for (_id, entry) in self.entries.iter_mut() {
            if entry.access_count >= 3 && entry.tier == MemoryTier::Working {
                entry.tier = MemoryTier::Core;
                promoted.push(entry.id.clone());
                let _ = self.save_to_markdown(entry);
                info!("Memory promoted to Core: {} - {}", entry.id, entry.content.chars().take(50).collect::<String>());
            }
        }

        // Archive old peripheral entries
        for (id, entry) in self.entries.iter() {
            if entry.tier == MemoryTier::Peripheral {
                let age = now - entry.created_at;
                if age > 14 * 86400 {
                    let _ = self.save_to_markdown(entry);
                    self.entries.remove(id);
                    info!("Archived old peripheral memory: {}", id);
                }
            }
        }

        promoted
    }

    fn save_to_sqlite(&self) -> Result<()> {
        let conn = Connection::open(&self.db_path)?;
        conn.execute_batch(
            "CREATE TABLE IF NOT EXISTS memories (
                id TEXT PRIMARY KEY,
                content TEXT NOT NULL,
                category TEXT NOT NULL,
                tier TEXT NOT NULL,
                tags TEXT DEFAULT '[]',
                confidence REAL DEFAULT 0.5,
                created_at INTEGER NOT NULL,
                updated_at INTEGER NOT NULL,
                access_count INTEGER DEFAULT 0,
                source TEXT NOT NULL,
                session_id TEXT
            );"
        )?;

        for (_id, entry) in &self.entries {
            conn.execute(
                "INSERT OR REPLACE INTO memories (id, content, category, tier, tags, confidence, created_at, updated_at, access_count, source, session_id)
                 VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, ?9, ?10, ?11)",
                rusqlite::params![
                    &entry.id, &entry.content, entry.category.to_string(),
                    entry.tier.to_string(), serde_json::to_string(&entry.tags)?,
                    entry.confidence, entry.created_at, entry.updated_at,
                    entry.access_count, &entry.source, &entry.session_id,
                ],
            )?;
        }
        Ok(())
    }

    fn save_to_markdown(&self, entry: &MemoryEntry) -> Result<()> {
        let date_dir = PathBuf::from(&self.md_path).join(
            Utc::from_timestamp(entry.created_at as i64, 0)
                .map(|dt| dt.format("%Y-%m").to_string())
                .unwrap_or_else(|| "unknown".to_string())
        );
        fs::create_dir_all(&date_dir)?;

        let filename = format!("{}.md", entry.id);
        let filepath = date_dir.join(filename);

        let mut file = fs::File::create(&filepath)?;
        writeln!(file, "# {}", entry.category)?;
        writeln!(file, "---")?;
        writeln!(file, "id: {}", entry.id)?;
        writeln!(file, "tier: {}", entry.tier)?;
        writeln!(file, "confidence: {}", entry.confidence)?;
        writeln!(file, "created_at: {}", entry.created_at)?;
        writeln!(file, "tags: {:?}", entry.tags)?;
        writeln!(file, "---")?;
        writeln!(file)?;
        writeln!(file, "{}", entry.content)?;

        debug!("Saved memory to markdown: {:?}", filepath);
        Ok(())
    }

    pub fn count(&self) -> usize { self.entries.len() }
    pub fn tier_stats(&self) -> HashMap<String, usize> {
        let mut stats = HashMap::new();
        for entry in self.entries.values() {
            let tier = entry.tier.to_string();
            *stats.entry(tier).or_insert(0) += 1;
        }
        stats
    }
}

impl Default for LongTermMemory {
    fn default() -> Self { Self::new("./data/memory") }
}

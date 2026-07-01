//! Long term memory
use super::{MemoryEntry, MemoryError, MemoryStats, Result, MemoryCategory};
use std::collections::HashMap;
use std::path::PathBuf;
use chrono::Utc;

pub struct LongTermMemory {
    entries: HashMap<String, MemoryEntry>,
    index_by_category: HashMap<String, Vec<String>>,
    storage_path: Option<PathBuf>,
}

impl LongTermMemory {
    pub fn new(storage_path: Option<PathBuf>) -> Self {
        Self {
            entries: HashMap::new(),
            index_by_category: HashMap::new(),
            storage_path,
        }
    }

    pub fn add(&mut self, entry: MemoryEntry) {
        let cat = entry.category.to_string();
        self.index_by_category.entry(cat).or_insert_with(Vec::new).push(entry.id.clone());
        self.entries.insert(entry.id.clone(), entry);
    }

    pub fn get(&self, id: &str) -> Result<&MemoryEntry> {
        self.entries.get(id).ok_or(MemoryError::NotFound(id.to_string()))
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

    pub fn search_recent(&self, days: u64) -> Vec<&MemoryEntry> {
        let cutoff = Utc::now().timestamp() as u64 - days * 86400;
        self.entries.values().filter(|e| e.created_at >= cutoff).collect()
    }

    pub fn get_stats(&self) -> MemoryStats {
        let mut by_category = HashMap::new();
        let mut expired = 0;
        for entry in self.entries.values() {
            let cat = entry.category.to_string();
            *by_category.entry(cat).or_insert(0) += 1;
            if entry.is_expired() { expired += 1; }
        }
        MemoryStats {
            total_entries: self.entries.len(),
            by_category,
            total_storage_size: 0,
            session_count: 0,
            expired_count: expired,
        }
    }

    pub fn count(&self) -> usize { self.entries.len() }
}

impl Default for LongTermMemory {
    fn default() -> Self { Self::new(None) }
}

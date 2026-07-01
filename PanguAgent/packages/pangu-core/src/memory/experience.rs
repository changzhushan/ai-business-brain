//! Experience memory
use super::{MemoryEntry, MemoryError, MemoryStats, Result};
use std::collections::VecDeque;

pub struct ExperienceMemory {
    entries: VecDeque<MemoryEntry>,
    max_size: usize,
}

impl ExperienceMemory {
    pub fn new(max_size: usize) -> Self {
        Self { entries: VecDeque::with_capacity(max_size), max_size }
    }

    pub fn add(&mut self, entry: MemoryEntry) {
        self.entries.push_back(entry);
        while self.entries.len() > self.max_size {
            self.entries.pop_front();
        }
    }

    pub fn get(&self, id: &str) -> Option<&MemoryEntry> {
        self.entries.iter().find(|e| e.id == id)
    }

    pub fn get_all(&self) -> Vec<&MemoryEntry> {
        self.entries.iter().collect()
    }

    pub fn get_top_experiences(&self, n: usize) -> Vec<&MemoryEntry> {
        let mut sorted: Vec<&MemoryEntry> = self.entries.iter().collect();
        sorted.sort_by(|a, b| b.importance.partial_cmp(&a.importance).unwrap_or(std::cmp::Ordering::Equal));
        sorted.into_iter().take(n).collect()
    }

    pub fn count(&self) -> usize { self.entries.len() }

    pub fn clear(&mut self) { self.entries.clear(); }
}

impl Default for ExperienceMemory {
    fn default() -> Self { Self::new(1000) }
}

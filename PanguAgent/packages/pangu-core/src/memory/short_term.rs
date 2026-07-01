//! Short term memory
use super::{MemoryEntry, MemoryError, MemoryStats, Result};
use std::collections::{HashMap, VecDeque};
use chrono::Utc;

pub struct ShortTermMemory {
    sessions: HashMap<String, VecDeque<MemoryEntry>>,
    max_messages_per_session: usize,
    max_message_length: usize,
    storage_path: Option<std::path::PathBuf>,
    active_session: String,
}

impl ShortTermMemory {
    pub fn new(max_messages: usize, storage_path: Option<std::path::PathBuf>) -> Self {
        let sid = format!("session_{:08x}", rand::random::<u32>());
        Self {
            sessions: HashMap::new(),
            max_messages_per_session: max_messages,
            max_message_length: 4096,
            storage_path,
            active_session: sid,
        }
    }

    pub fn switch_session(&mut self, sid: &str) {
        self.active_session = sid.to_string();
        if !self.sessions.contains_key(sid) {
            self.sessions.insert(sid.to_string(), VecDeque::new());
        }
    }

    pub fn current_session(&self) -> &str { &self.active_session }

    pub fn add(&mut self, content: impl Into<String>, source: impl Into<String>) {
        let mut content = content.into();
        if content.len() > self.max_message_length {
            content = format!("{}...", &content[..self.max_message_length]);
        }
        let entry = MemoryEntry::new(content, super::MemoryCategory::Task,
            Some(self.active_session.clone()), source);
        let msgs = self.sessions.entry(self.active_session.clone()).or_insert_with(VecDeque::new);
        msgs.push_back(entry);
        while msgs.len() > self.max_messages_per_session {
            msgs.pop_front();
        }
    }

    pub fn get_context(&self) -> String {
        self.sessions.get(&self.active_session)
            .map(|msgs| msgs.iter()
                .map(|m| format!("[{}] {}: {}", m.created_at, m.source, m.content))
                .collect::<Vec<_>>().join("\n"))
            .unwrap_or_default()
    }

    pub fn get_messages(&self) -> Vec<&MemoryEntry> {
        self.sessions.get(&self.active_session)
            .map(|m| m.iter().collect())
            .unwrap_or_default()
    }

    pub fn get_session_messages(&self, sid: &str) -> Vec<&MemoryEntry> {
        self.sessions.get(sid).map(|m| m.iter().collect()).unwrap_or_default()
    }

    pub fn clear_current(&mut self) {
        self.sessions.remove(&self.active_session);
    }

    pub fn session_count(&self) -> usize { self.sessions.len() }
    pub fn total_messages(&self) -> usize { self.sessions.values().map(|m| m.len()).sum() }
}

impl Default for ShortTermMemory {
    fn default() -> Self { Self::new(100, None) }
}

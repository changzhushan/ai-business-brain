//! 短期记忆 - 会话级
//! 
//! 管理当前会话的对话历史
//! 支持多会话切换
//! 自动裁剪超出限制的消息

use std::collections::{HashMap, VecDeque};
use crate::MemoryEntry;
use crate::MemoryCategory;

pub struct ShortTermMemory {
    sessions: HashMap<String, VecDeque<MemoryEntry>>,
    max_messages_per_session: usize,
    active_session: String,
}

impl ShortTermMemory {
    pub fn new() -> Self {
        let sid = uuid::Uuid::new_v4().to_string();
        Self {
            sessions: HashMap::new(),
            max_messages_per_session: 100,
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
        let entry = MemoryEntry::new(content, MemoryCategory::Events, source);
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

    pub fn clear_current(&mut self) {
        self.sessions.remove(&self.active_session);
        let sid = uuid::Uuid::new_v4().to_string();
        self.active_session = sid;
    }

    pub fn session_count(&self) -> usize { self.sessions.len() }
    pub fn total_messages(&self) -> usize { self.sessions.values().map(|m| m.len()).sum() }
}

impl Default for ShortTermMemory {
    fn default() -> Self { Self::new() }
}

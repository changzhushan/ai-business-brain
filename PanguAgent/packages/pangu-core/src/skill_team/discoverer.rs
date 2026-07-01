//! Discoverer module
use anyhow::Result;
use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Serialize, Deserialize)]
pub enum DiscoverySource {
    Registry,
    Local,
    Remote,
}

pub struct Discoverer {
    discovery_sources: Vec<DiscoverySource>,
}

impl Discoverer {
    pub fn new() -> Self {
        Self {
            discovery_sources: Vec::new(),
        }
    }

    pub fn add_source(&mut self, source: DiscoverySource) {
        self.discovery_sources.push(source);
    }

    pub fn discover(&self) -> Result<Vec<String>> {
        Ok(Vec::new())
    }
}

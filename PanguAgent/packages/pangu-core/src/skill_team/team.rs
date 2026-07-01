//! Team module
use super::discoverer::Discoverer;
use super::installer::Installer;
use anyhow::Result;

pub struct SkillTeam {
    discoverer: Discoverer,
    installer: Installer,
}

impl SkillTeam {
    pub fn new() -> Self {
        Self {
            discoverer: Discoverer::new(),
            installer: Installer::new(),
        }
    }

    pub fn build_team(&self) -> Result<Vec<String>> {
        let discovered = self.discoverer.discover()?;
        Ok(discovered)
    }
}

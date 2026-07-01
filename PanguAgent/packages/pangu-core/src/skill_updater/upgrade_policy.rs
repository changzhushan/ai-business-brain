//! Upgrade policy module
use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Serialize, Deserialize)]
pub enum UpgradePolicy {
    Automatic,
    Manual,
    SecurityOnly,
}

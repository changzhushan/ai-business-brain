//! 技能自动调用体系 - 主模块
//! 
//! 提供技能扫描、智能匹配、自动加载、缓存和反馈学习功能

pub mod skill_registry;
pub mod skill_matcher;
pub mod skill_cache;
pub mod auto_loader;

pub use skill_registry::*;
pub use skill_matcher::*;
pub use skill_cache::*;
pub use auto_loader::*;

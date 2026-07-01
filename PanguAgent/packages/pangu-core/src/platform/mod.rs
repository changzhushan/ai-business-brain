//! 平台抽象层 (PAL)
//! 屏蔽Windows/macOS/Linux/HarmonyOS差异

use serde::{Deserialize, Serialize};
use std::fs;
use std::path::Path;

/// 平台类型
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub enum PlatformType {
    Windows,
    MacOS,
    Linux,
    HarmonyOS,
    Unknown,
}

/// 平台抽象接口
pub trait Platform {
    fn os_type(&self) -> PlatformType;
    fn home_dir(&self) -> String;
    fn config_dir(&self) -> String;
    fn cache_dir(&self) -> String;
    fn temp_dir(&self) -> String;
    fn separator(&self) -> char;
    fn path_separator(&self) -> &str;
    fn is_admin(&self) -> bool;
    fn get_env(&self, key: &str) -> Option<String>;
    fn set_env(&self, key: &str, value: &str);
    fn execute_command(&self, cmd: &str, args: &[&str]) -> Result<String>;
    fn read_file(&self, path: &str) -> Result<String>;
    fn write_file(&self, path: &str, content: &str) -> Result<()>;
    fn list_directory(&self, path: &str) -> Result<Vec<String>>;
    fn file_exists(&self, path: &str) -> bool;
    fn create_directory(&self, path: &str) -> Result<()>;
    fn copy_file(&self, src: &str, dst: &str) -> Result<()>;
    fn delete_file(&self, path: &str) -> Result<()>;
}

#[derive(Debug, thiserror::Error)]
pub enum PlatformError {
    #[error("IO error: {0}")]
    IoError(String),
    #[error("Permission denied: {0}")]
    PermissionDenied(String),
    #[error("Command execution failed: {0}")]
    CommandFailed(String),
    #[error("Path not found: {0}")]
    PathNotFound(String),
}

pub type Result<T> = std::result::Result<T, PlatformError>;

fn io_err(e: std::io::Error) -> PlatformError {
    PlatformError::IoError(e.to_string())
}

/// Windows平台实现
pub struct WindowsPlatform;

impl Platform for WindowsPlatform {
    fn os_type(&self) -> PlatformType { PlatformType::Windows }
    fn home_dir(&self) -> String { std::env::var("USERPROFILE").unwrap_or_default() }
    fn config_dir(&self) -> String { format!("{}/.pangu", std::env::var("APPDATA").unwrap_or_default()) }
    fn cache_dir(&self) -> String { format!("{}/.cache/pangu", std::env::var("LOCALAPPDATA").unwrap_or_default()) }
    fn temp_dir(&self) -> String { std::env::var("TEMP").unwrap_or_default() }
    fn separator(&self) -> char { '\\' }
    fn path_separator(&self) -> &str { ";" }
    fn is_admin(&self) -> bool { false }
    fn get_env(&self, key: &str) -> Option<String> { std::env::var(key).ok() }
    fn set_env(&self, key: &str, value: &str) { std::env::set_var(key, value); }
    fn execute_command(&self, _cmd: &str, _args: &[&str]) -> Result<String> { Ok(String::new()) }
    fn read_file(&self, path: &str) -> Result<String> { fs::read_to_string(path).map_err(|e| PlatformError::IoError(e.to_string())) }
    fn write_file(&self, path: &str, content: &str) -> Result<()> { fs::write(path, content).map_err(|e| PlatformError::IoError(e.to_string())) }
    fn list_directory(&self, path: &str) -> Result<Vec<String>> {
        let entries = fs::read_dir(path).map_err(|e| PlatformError::IoError(e.to_string()))?;
        entries.map(|e| e.map(|f| f.file_name().to_string_lossy().to_string()).map_err(|e| PlatformError::IoError(e.to_string()))).collect()
    }
    fn file_exists(&self, path: &str) -> bool { Path::new(path).exists() }
    fn create_directory(&self, path: &str) -> Result<()> { fs::create_dir_all(path).map_err(|e| PlatformError::IoError(e.to_string())) }
    fn copy_file(&self, _src: &str, _dst: &str) -> Result<()> { Ok(()) }
    fn delete_file(&self, path: &str) -> Result<()> { fs::remove_file(path).map_err(|e| PlatformError::IoError(e.to_string())) }
}

/// Linux平台实现
pub struct LinuxPlatform;

impl Platform for LinuxPlatform {
    fn os_type(&self) -> PlatformType { PlatformType::Linux }
    fn home_dir(&self) -> String { std::env::var("HOME").unwrap_or_default() }
    fn config_dir(&self) -> String { format!("{}/.pangu", std::env::var("HOME").unwrap_or_default()) }
    fn cache_dir(&self) -> String { format!("{}/.cache/pangu", std::env::var("HOME").unwrap_or_default()) }
    fn temp_dir(&self) -> String { "/tmp".to_string() }
    fn separator(&self) -> char { '/' }
    fn path_separator(&self) -> &str { ":" }
    fn is_admin(&self) -> bool { false }
    fn get_env(&self, key: &str) -> Option<String> { std::env::var(key).ok() }
    fn set_env(&self, key: &str, value: &str) { std::env::set_var(key, value); }
    fn execute_command(&self, _cmd: &str, _args: &[&str]) -> Result<String> { Ok(String::new()) }
    fn read_file(&self, path: &str) -> Result<String> { fs::read_to_string(path).map_err(|e| PlatformError::IoError(e.to_string())) }
    fn write_file(&self, path: &str, content: &str) -> Result<()> { fs::write(path, content).map_err(|e| PlatformError::IoError(e.to_string())) }
    fn list_directory(&self, path: &str) -> Result<Vec<String>> {
        let entries = fs::read_dir(path).map_err(|e| PlatformError::IoError(e.to_string()))?;
        entries.map(|e| e.map(|f| f.file_name().to_string_lossy().to_string()).map_err(|e| PlatformError::IoError(e.to_string()))).collect()
    }
    fn file_exists(&self, path: &str) -> bool { Path::new(path).exists() }
    fn create_directory(&self, path: &str) -> Result<()> { fs::create_dir_all(path).map_err(|e| PlatformError::IoError(e.to_string())) }
    fn copy_file(&self, _src: &str, _dst: &str) -> Result<()> { Ok(()) }
    fn delete_file(&self, path: &str) -> Result<()> { fs::remove_file(path).map_err(|e| PlatformError::IoError(e.to_string())) }
}

/// macOS平台实现
pub struct MacOsPlatform;

impl Platform for MacOsPlatform {
    fn os_type(&self) -> PlatformType { PlatformType::MacOS }
    fn home_dir(&self) -> String { std::env::var("HOME").unwrap_or_default() }
    fn config_dir(&self) -> String { format!("{}/.pangu", std::env::var("HOME").unwrap_or_default()) }
    fn cache_dir(&self) -> String { format!("{}/Library/Caches/pangu", std::env::var("HOME").unwrap_or_default()) }
    fn temp_dir(&self) -> String { "/tmp".to_string() }
    fn separator(&self) -> char { '/' }
    fn path_separator(&self) -> &str { ":" }
    fn is_admin(&self) -> bool { false }
    fn get_env(&self, key: &str) -> Option<String> { std::env::var(key).ok() }
    fn set_env(&self, key: &str, value: &str) { std::env::set_var(key, value); }
    fn execute_command(&self, _cmd: &str, _args: &[&str]) -> Result<String> { Ok(String::new()) }
    fn read_file(&self, path: &str) -> Result<String> { fs::read_to_string(path).map_err(|e| PlatformError::IoError(e.to_string())) }
    fn write_file(&self, path: &str, content: &str) -> Result<()> { fs::write(path, content).map_err(|e| PlatformError::IoError(e.to_string())) }
    fn list_directory(&self, path: &str) -> Result<Vec<String>> {
        let entries = fs::read_dir(path).map_err(|e| PlatformError::IoError(e.to_string()))?;
        entries.map(|e| e.map(|f| f.file_name().to_string_lossy().to_string()).map_err(|e| PlatformError::IoError(e.to_string()))).collect()
    }
    fn file_exists(&self, path: &str) -> bool { Path::new(path).exists() }
    fn create_directory(&self, path: &str) -> Result<()> { fs::create_dir_all(path).map_err(|e| PlatformError::IoError(e.to_string())) }
    fn copy_file(&self, _src: &str, _dst: &str) -> Result<()> { Ok(()) }
    fn delete_file(&self, path: &str) -> Result<()> { fs::remove_file(path).map_err(|e| PlatformError::IoError(e.to_string())) }
}

/// HarmonyOS平台实现
pub struct HarmonyOsPlatform;

impl Platform for HarmonyOsPlatform {
    fn os_type(&self) -> PlatformType { PlatformType::HarmonyOS }
    fn home_dir(&self) -> String { "/data/user/0/dev.pangu/files".to_string() }
    fn config_dir(&self) -> String { format!("{}/.pangu", self.home_dir()) }
    fn cache_dir(&self) -> String { format!("{}/cache/pangu", self.home_dir()) }
    fn temp_dir(&self) -> String { format!("{}/tmp", self.home_dir()) }
    fn separator(&self) -> char { '/' }
    fn path_separator(&self) -> &str { ":" }
    fn is_admin(&self) -> bool { false }
    fn get_env(&self, key: &str) -> Option<String> { std::env::var(key).ok() }
    fn set_env(&self, key: &str, value: &str) { std::env::set_var(key, value); }
    fn execute_command(&self, _cmd: &str, _args: &[&str]) -> Result<String> { Ok(String::new()) }
    fn read_file(&self, path: &str) -> Result<String> { fs::read_to_string(path).map_err(|e| PlatformError::IoError(e.to_string())) }
    fn write_file(&self, path: &str, content: &str) -> Result<()> { fs::write(path, content).map_err(|e| PlatformError::IoError(e.to_string())) }
    fn list_directory(&self, path: &str) -> Result<Vec<String>> {
        let entries = fs::read_dir(path).map_err(|e| PlatformError::IoError(e.to_string()))?;
        entries.map(|e| e.map(|f| f.file_name().to_string_lossy().to_string()).map_err(|e| PlatformError::IoError(e.to_string()))).collect()
    }
    fn file_exists(&self, path: &str) -> bool { Path::new(path).exists() }
    fn create_directory(&self, path: &str) -> Result<()> { fs::create_dir_all(path).map_err(|e| PlatformError::IoError(e.to_string())) }
    fn copy_file(&self, _src: &str, _dst: &str) -> Result<()> { Ok(()) }
    fn delete_file(&self, path: &str) -> Result<()> { fs::remove_file(path).map_err(|e| PlatformError::IoError(e.to_string())) }
}

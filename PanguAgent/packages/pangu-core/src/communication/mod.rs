//! 通信模块
//! 跨进程、跨网络通信抽象

use serde::{Deserialize, Serialize};

/// 消息格式
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CommunicationMessage {
    pub id: String,
    pub from: String,
    pub to: String,
    pub r#type: MessageType,
    pub payload: Vec<u8>,
    pub timestamp: u64,
    pub metadata: std::collections::HashMap<String, String>,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub enum MessageType {
    Request,
    Response,
    Notification,
    Event,
    Command,
    Status,
}

/// 通信通道
pub trait CommunicationChannel {
    fn send(&self, msg: CommunicationMessage) -> PgResult<()>;
    fn receive(&self) -> PgResult<CommunicationMessage>;
    fn broadcast(&self, msg: CommunicationMessage) -> PgResult<usize>;
    fn subscribe(&mut self, topic: &str, handler: Box<dyn Fn(CommunicationMessage) + Send>) -> PgResult<String>;
    fn unsubscribe(&mut self, subscription_id: &str) -> PgResult<()>;
}

#[derive(Debug, thiserror::Error)]
pub enum CommError {
    #[error("Send failed: {0}")]
    SendFailed(String),
    #[error("Receive failed: {0}")]
    ReceiveFailed(String),
    #[error("Channel closed")]
    ChannelClosed,
}

pub type PgResult<T> = std::result::Result<T, CommError>;

/// 内存通信通道
pub struct MemoryChannel {
    pub messages: Vec<CommunicationMessage>,
}

impl MemoryChannel {
    pub fn new() -> Self {
        Self { messages: vec![] }
    }
}

impl CommunicationChannel for MemoryChannel {
    fn send(&self, _msg: CommunicationMessage) -> PgResult<()> { Ok(()) }
    fn receive(&self) -> PgResult<CommunicationMessage> { Ok(CommunicationMessage { id: "".to_string(), from: "".to_string(), to: "".to_string(), r#type: MessageType::Notification, payload: vec![], timestamp: 0, metadata: std::collections::HashMap::new() }) }
    fn broadcast(&self, _msg: CommunicationMessage) -> PgResult<usize> { Ok(0) }
    fn subscribe(&mut self, _topic: &str, _handler: Box<dyn Fn(CommunicationMessage) + Send>) -> PgResult<String> { Ok("sub-1".to_string()) }
    fn unsubscribe(&mut self, _subscription_id: &str) -> PgResult<()> { Ok(()) }
}

impl Default for MemoryChannel {
    fn default() -> Self { Self::new() }
}





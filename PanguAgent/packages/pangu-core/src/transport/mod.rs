//! 传输层模块
//! 支持 Stdio, TCP, HTTP, gRPC, WebSocket

use serde::{Deserialize, Serialize};

/// 传输协议
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub enum TransportProtocol {
    Stdio,
    Tcp,
    Http,
    Grpc,
    WebSocket,
}

/// 传输配置
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct TransportConfig {
    pub protocol: TransportProtocol,
    pub address: String,
    pub port: u16,
    pub timeout: u64,
    pub max_connections: usize,
}

impl Default for TransportConfig {
    fn default() -> Self {
        Self {
            protocol: TransportProtocol::Stdio,
            address: "127.0.0.1".to_string(),
            port: 8080,
            timeout: 30,
            max_connections: 100,
        }
    }
}

/// 传输层Trait
pub trait Transport {
    fn send(&self, data: Vec<u8>) -> PgResult<()>;
    fn receive(&self) -> PgResult<Vec<u8>>;
    fn connect(&mut self) -> PgResult<()>;
    fn disconnect(&mut self) -> PgResult<()>;
    fn is_connected(&self) -> bool;
}

#[derive(Debug, thiserror::Error)]
pub enum TransportError {
    #[error("Connection failed: {0}")]
    ConnectionFailed(String),
    #[error("Send failed: {0}")]
    SendFailed(String),
    #[error("Receive failed: {0}")]
    ReceiveFailed(String),
    #[error("Timeout")]
    Timeout,
    #[error("Protocol error: {0}")]
    ProtocolError(String),
}

pub type PgResult<T> = std::result::Result<T, TransportError>;

/// Stdio传输
pub struct StdioTransport;

impl Transport for StdioTransport {
    fn send(&self, _data: Vec<u8>) -> PgResult<()> { Ok(()) }
    fn receive(&self) -> PgResult<Vec<u8>> { Ok(vec![]) }
    fn connect(&mut self) -> PgResult<()> { Ok(()) }
    fn disconnect(&mut self) -> PgResult<()> { Ok(()) }
    fn is_connected(&self) -> bool { true }
}

/// TCP传输
pub struct TcpTransport {
    pub address: String,
    pub port: u16,
    connected: bool,
}

impl TcpTransport {
    pub fn new(address: String, port: u16) -> Self {
        Self { address, port, connected: false }
    }
}

impl Transport for TcpTransport {
    fn send(&self, _data: Vec<u8>) -> PgResult<()> { Ok(()) }
    fn receive(&self) -> PgResult<Vec<u8>> { Ok(vec![]) }
    fn connect(&mut self) -> PgResult<()> { self.connected = true; Ok(()) }
    fn disconnect(&mut self) -> PgResult<()> { self.connected = false; Ok(()) }
    fn is_connected(&self) -> bool { self.connected }
}

/// HTTP传输
pub struct HttpTransport {
    pub base_url: String,
}

impl HttpTransport {
    pub fn new(base_url: String) -> Self {
        Self { base_url }
    }
}

impl Transport for HttpTransport {
    fn send(&self, _data: Vec<u8>) -> PgResult<()> { Ok(()) }
    fn receive(&self) -> PgResult<Vec<u8>> { Ok(vec![]) }
    fn connect(&mut self) -> PgResult<()> { Ok(()) }
    fn disconnect(&mut self) -> PgResult<()> { Ok(()) }
    fn is_connected(&self) -> bool { true }
}




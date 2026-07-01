//! 消息适配器模块
//! 支持国内外主流聊天平台和通讯工具

use serde::{Deserialize, Serialize};
use serde_json::Value;
use std::collections::HashMap;

/// 消息类型枚举
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub enum MessageType {
    Text,
    Image,
    Video,
    Audio,
    File,
    Location,
    Contact,
    Sticker,
    Emoji,
    Voice,
    Card,
    Link,
    Code,
    Table,
    Chart,
    Map,
    Poll,
    Quiz,
    Game,
    Music,
    Article,
    RichText,
    HTML,
    Markdown,
    JSON,
    Binary,
    Custom(String),
}

/// 消息结构体
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Message {
    pub id: String,
    pub r#type: MessageType,
    pub content: String,
    pub sender: SenderInfo,
    pub recipient: RecipientInfo,
    pub timestamp: u64,
    pub metadata: HashMap<String, Value>,
    pub attachments: Vec<Attachment>,
    pub reactions: Vec<Reaction>,
    pub replies: Vec<String>,
    pub forwards: Vec<String>,
    pub status: MessageStatus,
    pub encryption: EncryptionType,
    pub priority: MessagePriority,
    pub ttl: Option<u64>,
    pub retry_count: u32,
    pub max_retries: u32,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SenderInfo {
    pub id: String,
    pub name: String,
    pub avatar: Option<String>,
    pub platform: PlatformType,
    pub verified: bool,
    pub bot: bool,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct RecipientInfo {
    pub id: String,
    pub name: String,
    pub platform: PlatformType,
    pub group: Option<GroupInfo>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct GroupInfo {
    pub id: String,
    pub name: String,
    pub members: Vec<MemberInfo>,
    pub admin_ids: Vec<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct MemberInfo {
    pub id: String,
    pub name: String,
    pub role: MemberRole,
    pub joined_at: u64,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub enum MemberRole {
    Owner,
    Admin,
    Moderator,
    Member,
    Guest,
    Bot,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub enum MessageStatus {
    Sent,
    Delivered,
    Read,
    Failed,
    Pending,
    Archived,
    Deleted,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub enum EncryptionType {
    None,
    TLS,
    EndToEnd,
    Custom(String),
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub enum MessagePriority {
    Low,
    Normal,
    High,
    Critical,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Attachment {
    pub id: String,
    pub type_: AttachmentType,
    pub url: String,
    pub size: u64,
    pub mime_type: String,
    pub thumbnail: Option<String>,
    pub metadata: HashMap<String, Value>,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub enum AttachmentType {
    Image,
    Video,
    Audio,
    File,
    Document,
    Sticker,
    Emoji,
    Location,
    Contact,
    Custom(String),
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct Reaction {
    pub emoji: String,
    pub user_id: String,
    pub timestamp: u64,
}

/// 支持的平台（精简版）
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub enum PlatformType {
    // 国际平台
    WhatsApp,
    Telegram,
    Discord,
    Slack,
    MicrosoftTeams,
    FacebookMessenger,
    Instagram,
    Twitter,
    Signal,
    Line,
    iMessage,
    SMS,
    Email,
    Matrix,
    RocketChat,
    Zulip,
    Mattermost,
    IRC,
    XMPP,
    Skype,
    Viber,
    QQ,
    // 国内平台
    WeChat,
    WeChatWork,
    DingTalk,
    Feishu,
    Weibo,
    Xiaohongshu,
    Douyin,
    Kuaishou,
    Bilibili,
    Zhihu,
    Tieba,
    Douban,
    Alipay,
    WeChatPay,
    Meituan,
    Eleme,
    JD,
    Taobao,
    Pinduoduo,
    Toutiao,
    Xigua,
    Ximalaya,
    Dedao,
    TencentDocs,
    KingsoftDocs,
    ShimoDocs,
    Yuque,
    FeishuDocs,
    DingTalkDocs,
    TencentMeeting,
    DingTalkMeeting,
    WeComMeeting,
    HuaweiCloudMeeting,
    KingsoftMeeting,
    Zoom,
    Polyv,
    Rayvoyo,
    Goodtone,
    Allseen,
    Custom(String),
}

/// 消息适配器 Trait
pub trait MessageAdapter {
    fn send_message(&self, message: &Message) -> PgResult<String>;
    fn receive_message(&self, message_id: &str) -> PgResult<Message>;
    fn send_batch(&self, messages: Vec<&Message>) -> PgResult<Vec<String>>;
    fn subscribe(&self, callback: Box<dyn Fn(Message) + Send>) -> PgResult<String>;
    fn unsubscribe(&self, subscription_id: &str) -> PgResult<()>;
    fn get_history(&self, since: u64, limit: usize) -> PgResult<Vec<Message>>;
    fn health_check(&self) -> PgResult<()>;
}

/// 适配器错误类型
#[derive(Debug, thiserror::Error)]
pub enum MessengerError {
    #[error("Platform not supported: {0}")]
    PlatformNotSupported(String),
    #[error("Authentication failed: {0}")]
    AuthFailed(String),
    #[error("Rate limit exceeded: {0}")]
    RateLimit(String),
    #[error("Network error: {0}")]
    NetworkError(String),
    #[error("Message too large: {0}")]
    MessageTooLarge(String),
    #[error("Invalid message format: {0}")]
    InvalidMessage(String),
    #[error("Subscription not found: {0}")]
    SubscriptionNotFound(String),
    #[error("Platform API error: {0}")]
    PlatformAPIError(String),
    #[error("Timeout: {0}")]
    Timeout(String),
    #[error("Internal error: {0}")]
    InternalError(String),
}

pub type PgResult<T> = std::result::Result<T, MessengerError>;


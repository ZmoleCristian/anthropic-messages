#![deny(unused_must_use)]
#![deny(for_loops_over_fallibles)]
#![deny(dead_code)]
#![deny(unused_variables)]
#![deny(unused_assignments)]

mod client;
mod config;
mod content;
mod error;
mod ids;
mod open;
mod request;
mod response;
mod retry_after;
mod stream;

pub use client::Client;
pub use config::{ANTHROPIC_BASE_URL, ANTHROPIC_VERSION, Auth, Config};
pub use content::{
    Block, CacheControl, CacheTtl, Content, ContentBlock, ImageBlock, ImageSource, MediaType,
    RedactedThinkingBlock, Role, TextBlock, ThinkingBlock, ToolResultBlock, ToolUseBlock,
};
pub use error::MessagesError;
pub use ids::{
    ApiVersion, Base64Data, Beta, FileId, MessageId, ModelId, RedactedData, RequestId, Secret,
    Signature, ToolName, ToolUseId, UserId,
};
pub use open::{Kinds, Open};
pub use request::{
    BlockBinding, CountTokens, CreateMessage, CustomTool, Effort, Message, Metadata, OutputConfig,
    OutputFormat, PrefixMismatch, ServerTool, ServerToolKind, Thinking, ThinkingDisplay, Tool,
    ToolChoice,
};
pub use response::{
    ApiError, ApiErrorBody, ApiErrorKind, CacheCreation, MessageResponse, RefusalCategory,
    ServerToolUsage, ServiceTier, StopDetails, StopReason, TokenCount, Usage,
};
pub use retry_after::RetryAfter;
pub use url::Url;

pub use stream::{BlockDelta, Delta, DeltaUsage, Event, MessageDeltaBody, StreamEvent, events};

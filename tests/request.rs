use anthropic_messages::{
    Block, BlockBinding, CacheControl, CacheTtl, Content, CountTokens, CreateMessage, Effort,
    ImageSource, MediaType, Message, MessagesError, ModelId, Open, OutputConfig, PrefixMismatch,
    Role, ServerToolKind, TextBlock, Thinking, ThinkingDisplay, Tool, ToolName,
};
use serde_json::{Value, json};

const REQUEST: &str = include_str!("fixtures/request.json");

#[test]
fn full_request_round_trips() -> Result<(), MessagesError> {
    let wire: Value = serde_json::from_str(REQUEST)?;
    let request: CreateMessage = serde_json::from_str(REQUEST)?;
    assert_eq!(serde_json::to_value(&request)?, wire);
    assert_eq!(request.extra.get("speed"), Some(&json!("fast")));
    let tools = request.tools.clone().unwrap_or_default();
    assert!(
        matches!(tools.first(), Some(Tool::Custom(tool)) if tool.strict == Some(true) && tool.name == ToolName("nmap".to_owned()))
    );
    assert!(
        matches!(tools.get(1), Some(Tool::Server(tool)) if tool.kind == ServerToolKind::WebSearch20260209 && tool.config["max_uses"] == 3)
    );
    let Content::Blocks(blocks) = &request.messages[2].content else {
        panic!("tool result turn is not blocks");
    };
    let Open::Known(Block::ToolResult(result)) = &blocks[0] else {
        panic!("first block is not a tool result");
    };
    assert_eq!(result.is_error, Some(true));
    let Some(Content::Blocks(inner)) = &result.content else {
        panic!("tool result content is not blocks");
    };
    assert!(
        matches!(&inner[1], Open::Known(Block::Image(image)) if matches!(image.source, ImageSource::Base64 { media_type: MediaType::Png, .. }))
    );
    assert_eq!(request.messages[3].role, Role::System);
    Ok(())
}

#[test]
fn built_request_matches_wire_shape() -> Result<(), MessagesError> {
    let mut request = CreateMessage::new(
        ModelId("claude-opus-5-5".to_owned()),
        1024,
        vec![Message {
            role: Role::User,
            content: Content::Text("hi".to_owned()),
        }],
    );
    request.system = Some(Content::Blocks(vec![Open::Known(Block::Text(TextBlock {
        text: "sys".to_owned(),
        citations: None,
        cache_control: Some(CacheControl::Ephemeral {
            ttl: Some(CacheTtl::FiveMinutes),
        }),
    }))]));
    request.thinking = Some(Thinking::Adaptive {
        display: Some(ThinkingDisplay::Updates),
        block_binding: Some(BlockBinding {
            prefix_mismatch_behavior: PrefixMismatch::DropBlock,
        }),
    });
    request.output_config = Some(OutputConfig {
        effort: Some(Effort::Max),
        format: None,
    });
    let expected = json!({
        "model": "claude-opus-5-5",
        "max_tokens": 1024,
        "messages": [{"role": "user", "content": "hi"}],
        "system": [{"type": "text", "text": "sys", "cache_control": {"type": "ephemeral", "ttl": "5m"}}],
        "thinking": {"type": "adaptive", "display": "updates", "block_binding": {"prefix_mismatch_behavior": "drop_block"}},
        "output_config": {"effort": "max"}
    });
    assert_eq!(serde_json::to_value(&request)?, expected);
    Ok(())
}

#[test]
fn count_tokens_keeps_only_countable_fields() -> Result<(), MessagesError> {
    let request: CreateMessage = serde_json::from_str(REQUEST)?;
    let count = serde_json::to_value(CountTokens::from(&request))?;
    let keys: Vec<&str> = count
        .as_object()
        .map(|object| object.keys().map(String::as_str).collect())
        .unwrap_or_default();
    assert_eq!(
        keys,
        [
            "messages",
            "model",
            "system",
            "thinking",
            "tool_choice",
            "tools"
        ]
    );
    Ok(())
}

#[test]
fn thinking_variants_serialize() -> Result<(), MessagesError> {
    assert_eq!(
        serde_json::to_value(Thinking::Enabled {
            budget_tokens: 2048,
            display: None
        })?,
        json!({"type": "enabled", "budget_tokens": 2048})
    );
    assert_eq!(
        serde_json::to_value(Thinking::Disabled)?,
        json!({"type": "disabled"})
    );
    assert_eq!(
        serde_json::to_value(Thinking::BetweenTools)?,
        json!({"type": "between_tools"})
    );
    Ok(())
}

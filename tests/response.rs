use anthropic_messages::{
    ApiErrorBody, ApiErrorKind, Block, CacheCreation, MessageResponse, MessagesError, Open,
    RefusalCategory, RequestId, ServiceTier, Signature, StopDetails, StopReason, TokenCount,
    ToolName,
};
use serde_json::{Value, json};

#[test]
fn full_response_parses_and_keeps_unknowns() -> Result<(), MessagesError> {
    let response: MessageResponse = serde_json::from_str(include_str!("fixtures/response.json"))?;
    assert_eq!(response.stop_reason, Some(StopReason::ToolUse));
    assert!(
        matches!(&response.content[0], Open::Known(Block::Thinking(t)) if t.signature == Some(Signature("sig-2".to_owned())))
    );
    assert!(
        matches!(&response.content[1], Open::Known(Block::RedactedThinking(r)) if r.data.0 == "opaque")
    );
    assert!(matches!(&response.content[2], Open::Known(Block::Text(t)) if t.text == "Found it."));
    assert!(
        matches!(&response.content[3], Open::Known(Block::ToolUse(t)) if t.input == json!({"target": "10.0.0.2"}) && t.name == ToolName("nmap".to_owned()))
    );
    assert!(matches!(&response.content[4], Open::Unknown(raw) if raw["type"] == "server_tool_use"));
    assert_eq!(response.usage.cache_read_input_tokens, Some(2000));
    assert_eq!(response.usage.cache_creation_input_tokens, Some(100));
    assert_eq!(
        response.usage.cache_creation,
        Some(CacheCreation {
            ephemeral_5m_input_tokens: 40,
            ephemeral_1h_input_tokens: 60
        })
    );
    assert_eq!(
        response.usage.extra.get("inference_geo"),
        Some(&json!("us"))
    );
    assert_eq!(
        response.extra.get("vllm_extra"),
        Some(&json!({"latency_ms": 12}))
    );
    Ok(())
}

#[test]
fn unknown_stop_reason_is_kept() -> Result<(), MessagesError> {
    let response: MessageResponse =
        serde_json::from_str(include_str!("fixtures/response_other_stop.json"))?;
    assert_eq!(
        response.stop_reason,
        Some(StopReason::Other("brand_new_reason".to_owned()))
    );
    assert_eq!(
        serde_json::to_value(&response.stop_reason)?,
        json!("brand_new_reason")
    );
    Ok(())
}

#[test]
fn malformed_known_block_is_an_error() {
    let parsed: Result<MessageResponse, serde_json::Error> =
        serde_json::from_str(include_str!("fixtures/response_malformed_text.json"));
    assert!(matches!(parsed, Err(e) if e.to_string().contains("missing field `text`")));
}

#[test]
fn untyped_block_is_an_error() {
    let parsed: Result<Open<Block>, serde_json::Error> =
        serde_json::from_value(json!({"text": "x"}));
    assert!(matches!(parsed, Err(e) if e.to_string().contains("without a type tag")));
}

#[test]
fn error_body_and_token_count_parse() -> Result<(), MessagesError> {
    let body: ApiErrorBody = serde_json::from_str(include_str!("fixtures/error.json"))?;
    assert_eq!(body.error.kind, ApiErrorKind::OverloadedError);
    assert_eq!(body.request_id, Some(RequestId("req_1".to_owned())));
    let count: TokenCount = serde_json::from_str(include_str!("fixtures/count_tokens.json"))?;
    assert_eq!(count.input_tokens, 2095);
    let raw: Value = serde_json::from_str(include_str!("fixtures/error.json"))?;
    assert_eq!(raw["error"], serde_json::to_value(&body.error)?);
    Ok(())
}

#[test]
fn refusal_details_are_typed_and_open() -> Result<(), MessagesError> {
    let response: MessageResponse =
        serde_json::from_str(include_str!("fixtures/response_refusal.json"))?;
    assert_eq!(response.stop_reason, Some(StopReason::Refusal));
    assert_eq!(
        response.stop_details,
        Some(Open::Known(StopDetails::Refusal {
            category: Some(RefusalCategory::Cyber),
            explanation: Some("declined".to_owned()),
        }))
    );
    assert_eq!(
        response.usage.service_tier,
        Some(ServiceTier::Other("flex".to_owned()))
    );
    Ok(())
}

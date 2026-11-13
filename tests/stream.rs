use anthropic_messages::{
    ApiErrorKind, Block, BlockDelta, Event, MessagesError, Open, Signature, StopReason,
    StreamEvent, events,
};
use futures::executor::block_on;
use futures::stream::{self, StreamExt};

fn parse(sse: &'static str, chunk: usize) -> Vec<Result<StreamEvent, MessagesError>> {
    let chunks = sse
        .as_bytes()
        .chunks(chunk)
        .map(Ok::<&[u8], reqwest::Error>);
    block_on(events(stream::iter(chunks)).collect())
}

fn known(event: &StreamEvent) -> &str {
    match event {
        Open::Known(Event::MessageStart { .. }) => "message_start",
        Open::Known(Event::ContentBlockStart { .. }) => "content_block_start",
        Open::Known(Event::ContentBlockDelta {
            delta: Open::Known(BlockDelta::TextDelta { .. }),
            ..
        }) => "text",
        Open::Known(Event::ContentBlockDelta {
            delta: Open::Known(BlockDelta::ThinkingDelta { .. }),
            ..
        }) => "thinking",
        Open::Known(Event::ContentBlockDelta {
            delta: Open::Known(BlockDelta::SignatureDelta { .. }),
            ..
        }) => "signature",
        Open::Known(Event::ContentBlockDelta {
            delta: Open::Known(BlockDelta::InputJsonDelta { .. }),
            ..
        }) => "input_json",
        Open::Known(Event::ContentBlockDelta {
            delta: Open::Known(BlockDelta::CitationsDelta { .. }),
            ..
        }) => "citations",
        Open::Known(Event::ContentBlockDelta {
            delta: Open::Unknown(..),
            ..
        }) => "unknown_delta",
        Open::Known(Event::ContentBlockStop { .. }) => "content_block_stop",
        Open::Known(Event::MessageDelta { .. }) => "message_delta",
        Open::Known(Event::MessageStop) => "message_stop",
        Open::Known(Event::Ping) => "ping",
        Open::Known(Event::Error { .. }) => "error",
        Open::Unknown(..) => "unknown_event",
    }
}

#[test]
fn full_stream_parses_at_any_chunking() -> Result<(), MessagesError> {
    let expected = [
        "message_start",
        "content_block_start",
        "ping",
        "thinking",
        "signature",
        "content_block_stop",
        "content_block_start",
        "text",
        "unknown_delta",
        "content_block_stop",
        "content_block_start",
        "input_json",
        "input_json",
        "content_block_stop",
        "unknown_event",
        "message_delta",
        "message_stop",
    ];
    for chunk in [1, 7, 64, 100_000] {
        let parsed = parse(include_str!("fixtures/stream.sse"), chunk)
            .into_iter()
            .collect::<Result<Vec<StreamEvent>, MessagesError>>()?;
        let kinds: Vec<&str> = parsed.iter().map(known).collect();
        assert_eq!(kinds, expected, "chunk size {chunk}");
    }
    Ok(())
}

#[test]
fn stream_payloads_are_typed() -> Result<(), MessagesError> {
    let parsed = parse(include_str!("fixtures/stream.sse"), 13)
        .into_iter()
        .collect::<Result<Vec<StreamEvent>, MessagesError>>()?;
    assert!(
        matches!(&parsed[1], Open::Known(Event::ContentBlockStart { index: 0, content_block: Open::Known(Block::Thinking(t)) }) if t.signature.is_none())
    );
    assert!(
        matches!(&parsed[4], Open::Known(Event::ContentBlockDelta { delta: Open::Known(BlockDelta::SignatureDelta { signature }), .. }) if *signature == Signature("sig-3".to_owned()))
    );
    let json: String = parsed
        .iter()
        .map(|event| match event {
            Open::Known(Event::ContentBlockDelta {
                delta: Open::Known(BlockDelta::InputJsonDelta { partial_json }),
                ..
            }) => partial_json.as_str(),
            other => known(other).get(..0).unwrap_or(""),
        })
        .collect();
    assert_eq!(
        serde_json::from_str::<serde_json::Value>(&json)?,
        serde_json::json!({"target": "10.0.0.3"})
    );
    assert!(
        matches!(&parsed[15], Open::Known(Event::MessageDelta { delta, usage }) if delta.stop_reason == Some(StopReason::ToolUse) && usage.output_tokens == 89 && usage.input_tokens == Some(25))
    );
    assert!(matches!(&parsed[14], Open::Unknown(raw) if raw["tokens_per_second"] == 88));
    Ok(())
}

#[test]
fn error_event_is_typed() -> Result<(), MessagesError> {
    let parsed = parse(include_str!("fixtures/stream_error.sse"), 5)
        .into_iter()
        .collect::<Result<Vec<StreamEvent>, MessagesError>>()?;
    assert!(
        matches!(&parsed[..], [Open::Known(Event::Error { error })] if error.kind == ApiErrorKind::OverloadedError)
    );
    Ok(())
}

#[test]
fn bad_event_json_is_an_error() {
    let parsed = parse(
        "event: content_block_delta\ndata: {\"type\":\"content_block_delta\",\"index\":0}\n\n",
        4,
    );
    assert!(matches!(&parsed[..], [Err(MessagesError::Json(..))]));
}

# anthropic-messages

A typed Rust client for the Anthropic Messages API (`POST /v1/messages` and
`/v1/messages/count_tokens`). It works against Anthropic and against any
server that speaks the same wire format, such as a shim in front of vLLM.

It is a library only: request and response types, an async HTTP client on
reqwest with rustls, and the SSE stream as a typed event stream.

## Usage

```rust
use anthropic_messages::{
    Auth, Client, Config, Content, CreateMessage, Effort, Message, ModelId, OutputConfig,
    MessagesError, Role, Secret, Thinking, ThinkingDisplay, Url,
};
use futures_util::StreamExt;

async fn run(key: String) -> Result<(), MessagesError> {
    let mut config = Config::new(Auth::ApiKey(Secret(key)))?;
    config.base_url = Url::parse("http://10.0.0.5:8000")?;
    let client = Client::new(config)?;

    let mut request = CreateMessage::new(
        ModelId("claude-opus-5-5".to_owned()),
        64000,
        vec![Message { role: Role::User, content: Content::Text("hi".to_owned()) }],
    );
    request.thinking = Some(Thinking::Adaptive { display: Some(ThinkingDisplay::Summarized) });
    request.output_config = Some(OutputConfig { effort: Some(Effort::High), format: None });

    let reply = client.create(&request).await?;
    println!("{:?}", reply.content);
    let mut events = Box::pin(client.stream(&request).await?);
    while let Some(event) = events.next().await {
        println!("{:?}", event?);
    }
    Ok(())
}
```

## Configuration

`Config::new(auth)` fills the defaults: base URL `https://api.anthropic.com`,
`anthropic-version: 2023-06-01`, no extra headers, a fresh reqwest client.
Every field is public:

- `base_url`: a `Url`; the client appends `v1/messages` to its path, so a
  prefix such as `http://host/shim/` is kept.
- `auth`: `Auth::ApiKey` sends `x-api-key`, `Auth::Bearer` sends
  `Authorization: Bearer`. Both are marked sensitive in the header map.
- `version`: the `anthropic-version` header.
- `headers`: extra headers on every request (for example `anthropic-beta`).
- `http`: your own `reqwest::Client` (timeouts, proxies, pools).

## Coverage

- Content blocks: text (citations, `cache_control`), image (base64, URL,
  file id), `tool_use`, `tool_result` (`is_error`, text or block content),
  `thinking` (signature), `redacted_thinking`.
- Requests: `system` as text or blocks, custom tools (`strict`,
  `eager_input_streaming`, `cache_control`) and server tools, `tool_choice`,
  `thinking` (adaptive, enabled with budget, disabled, between_tools, and
  `display`), `output_config` (effort, JSON schema format), top-level
  `cache_control`, metadata, stop sequences, sampling. Mid-conversation
  `system` role messages. Any other field goes in `extra`, which is flattened
  into the body.
- Responses: usage with cache read, cache write and per-TTL cache creation,
  server tool usage and service tier; stop reason and refusal stop details.
- Stream: every event (`message_start`, `content_block_start`, `_delta`,
  `_stop`, `message_delta`, `message_stop`, `ping`, `error`) and every delta
  (`text_delta`, `input_json_delta`, `thinking_delta`, `signature_delta`,
  `citations_delta`). `events(bytes)` parses any SSE byte stream, so it also
  works on recorded bodies.
- Token counting: `CountTokens::from(&request)` keeps the fields the
  endpoint accepts.

## Unknown data

Servers may add fields, block types and event types; this crate keeps them
instead of failing or dropping them.

- Unknown fields land in an `extra` map on requests, responses and usage.
- Content blocks, stream events, deltas and stop details are `Open<K>`:
  `Open::Known(K)` for a type this crate knows, `Open::Unknown(Value)` for any
  other `type` tag, with the raw JSON kept. A known type with a malformed body
  is an error, not `Unknown`, so a broken block from a server is never
  silently reclassified. An object without a `type` tag is an error too.
- Open string sets (stop reason, refusal category, service tier, API error
  kind, server tool kind) are enums with an `Other(String)` variant.

## Types over strings

Identifiers and tags are types, not `String`: `ModelId`, `MessageId`,
`ToolUseId`, `ToolName`, `FileId`, `UserId`, `RequestId`, `Signature`,
`RedactedData`, `Base64Data`, `ApiVersion`, `Secret`, `MediaType`, `Role`,
`Effort`, `CacheTtl`, and the open enums above. `String` is left only for
free text: message text, thinking text, tool descriptions, stop sequences,
error messages and partial tool-input JSON.

## Errors

One enum, `MessagesError`, written by hand: transport (`Http`), header
(`Header`), JSON (`Json`), SSE framing (`Sse`), an API error body with its
status (`Api`), a non-success status whose body did not parse (`Status`,
which keeps the body and the parse error), a block without a type tag
(`Untyped`), and base URL problems (`BaseUrl`, `CannotBeABase`).

## Code law

The crate is judged by `lawkeeper` with the default `law.toml`: no comments in
`src/`, no silent error handling, no erased error types or `Result` aliases,
constants and defaults only in `src/config.rs`. Tests live in `tests/` and run
against recorded JSON and SSE fixtures in `tests/fixtures/`, with no network.

```sh
cargo test && lawkeeper
```

## Contributing

The code is judged by [lawkeeper](https://github.com/ZmoleCristian/lawkeeper),
also on crates.io:

```sh
cargo install lawkeeper
```

A pull request must pass `lawkeeper` with this repository's `law.toml`, and
`cargo test`.

## License

0BSD. Written from the public Messages API wire format.

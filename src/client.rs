use futures_util::Stream;
use reqwest::header::{AUTHORIZATION, HeaderMap, HeaderValue};
use reqwest::{Client as HttpClient, Response};
use serde::Serialize;
use url::Url;

use crate::config::{
    API_KEY_HEADER, Auth, BETA_HEADER, BETA_SEPARATOR, COUNT_TOKENS_PATH, Config, MESSAGES_PATH,
    VERSION_HEADER,
};
use crate::error::MessagesError;
use crate::ids::{Beta, Secret};
use crate::request::{CountTokens, CreateMessage};
use crate::response::{ApiErrorBody, MessageResponse, TokenCount};
use crate::retry_after::RetryAfter;
use crate::stream::{StreamEvent, events};

pub struct Client {
    http: HttpClient,
    messages_url: Url,
    count_tokens_url: Url,
    headers: HeaderMap,
}

#[derive(Serialize)]
struct Streaming<'a> {
    #[serde(flatten)]
    request: &'a CreateMessage,
    stream: bool,
}

impl Client {
    pub fn new(config: Config) -> Result<Client, MessagesError> {
        let mut headers = config.headers;
        headers.insert(VERSION_HEADER, HeaderValue::from_str(&config.version.0)?);
        let (name, secret) = match config.auth {
            Auth::ApiKey(Secret(key)) => (API_KEY_HEADER, key),
            Auth::Bearer(Secret(token)) => (AUTHORIZATION, format!("Bearer {token}")),
        };
        let mut secret = HeaderValue::from_str(&secret)?;
        secret.set_sensitive(true);
        headers.insert(name, secret);
        Ok(Client {
            http: config.http,
            messages_url: endpoint(&config.base_url, MESSAGES_PATH)?,
            count_tokens_url: endpoint(&config.base_url, COUNT_TOKENS_PATH)?,
            headers,
        })
    }

    pub async fn create(&self, request: &CreateMessage) -> Result<MessageResponse, MessagesError> {
        let response = self
            .send(&self.messages_url, request, &request.betas)
            .await?;
        Ok(serde_json::from_slice(&response.bytes().await?)?)
    }

    pub async fn count_tokens(&self, request: &CountTokens) -> Result<TokenCount, MessagesError> {
        let response = self
            .send(&self.count_tokens_url, request, &request.betas)
            .await?;
        Ok(serde_json::from_slice(&response.bytes().await?)?)
    }

    pub async fn stream(
        &self,
        request: &CreateMessage,
    ) -> Result<impl Stream<Item = Result<StreamEvent, MessagesError>> + use<>, MessagesError> {
        let body = Streaming {
            request,
            stream: true,
        };
        let response = self.send(&self.messages_url, &body, &request.betas).await?;
        Ok(events(response.bytes_stream()))
    }

    async fn send<B: Serialize>(
        &self,
        url: &Url,
        body: &B,
        betas: &[Beta],
    ) -> Result<Response, MessagesError> {
        let mut headers = self.headers.clone();
        if !betas.is_empty() {
            let joined: Vec<&str> = betas.iter().map(|beta| beta.0.as_str()).collect();
            headers.insert(
                BETA_HEADER,
                HeaderValue::from_str(&joined.join(BETA_SEPARATOR))?,
            );
        }
        let response = self
            .http
            .post(url.clone())
            .headers(headers)
            .json(body)
            .send()
            .await?;
        let status = response.status();
        if status.is_success() {
            return Ok(response);
        }
        let retry_after = RetryAfter::read(response.headers());
        let body = response.text().await?;
        match serde_json::from_str::<ApiErrorBody>(&body) {
            Ok(parsed) => Err(MessagesError::Api {
                status,
                error: parsed.error,
                retry_after,
            }),
            Err(parse) => Err(MessagesError::Status {
                status,
                body,
                parse,
                retry_after,
            }),
        }
    }
}

fn endpoint(base: &Url, path: &[&str]) -> Result<Url, MessagesError> {
    let mut url = base.clone();
    match url.path_segments_mut() {
        Ok(mut segments) => {
            segments.pop_if_empty().extend(path);
        }
        Err(()) => return Err(MessagesError::CannotBeABase(base.clone())),
    }
    Ok(url)
}

use std::error::Error;
use std::fmt::{self, Display, Formatter};

use eventsource_stream::EventStreamError;
use reqwest::StatusCode;
use reqwest::header::InvalidHeaderValue;
use serde_json::Value;
use url::{ParseError, Url};

use crate::response::ApiError;
use crate::retry_after::RetryAfter;

#[derive(Debug)]
pub enum MessagesError {
    Http(reqwest::Error),
    Header(InvalidHeaderValue),
    Json(serde_json::Error),
    Sse(EventStreamError<reqwest::Error>),
    Api {
        status: StatusCode,
        error: ApiError,
        retry_after: RetryAfter,
    },
    Status {
        status: StatusCode,
        body: String,
        parse: serde_json::Error,
        retry_after: RetryAfter,
    },
    Untyped(Value),
    BaseUrl(ParseError),
    CannotBeABase(Url),
}

impl Display for MessagesError {
    fn fmt(&self, f: &mut Formatter<'_>) -> Result<(), fmt::Error> {
        match self {
            MessagesError::Http(e) => write!(f, "http: {e}"),
            MessagesError::Header(e) => write!(f, "header value: {e}"),
            MessagesError::Json(e) => write!(f, "json: {e}"),
            MessagesError::Sse(e) => write!(f, "sse: {e}"),
            MessagesError::Api { status, error, .. } => {
                write!(f, "api {status}: {:?}: {}", error.kind, error.message)
            }
            MessagesError::Status {
                status,
                body,
                parse,
                ..
            } => write!(f, "api {status}, unparsed error body ({parse}): {body}"),
            MessagesError::Untyped(value) => write!(f, "object without a type tag: {value}"),
            MessagesError::BaseUrl(e) => write!(f, "base url: {e}"),
            MessagesError::CannotBeABase(url) => write!(f, "base url cannot take a path: {url}"),
        }
    }
}

impl Error for MessagesError {}

impl From<reqwest::Error> for MessagesError {
    fn from(e: reqwest::Error) -> Self {
        MessagesError::Http(e)
    }
}

impl From<InvalidHeaderValue> for MessagesError {
    fn from(e: InvalidHeaderValue) -> Self {
        MessagesError::Header(e)
    }
}

impl From<serde_json::Error> for MessagesError {
    fn from(e: serde_json::Error) -> Self {
        MessagesError::Json(e)
    }
}

impl From<ParseError> for MessagesError {
    fn from(e: ParseError) -> Self {
        MessagesError::BaseUrl(e)
    }
}

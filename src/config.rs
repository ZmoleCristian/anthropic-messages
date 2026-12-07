use reqwest::Client as HttpClient;
use reqwest::header::{HeaderMap, HeaderName};
use url::Url;

use crate::error::MessagesError;
use crate::ids::{ApiVersion, Secret};

pub const ANTHROPIC_BASE_URL: &str = "https://api.anthropic.com";
pub const ANTHROPIC_VERSION: &str = "2023-06-01";
pub(crate) const MESSAGES_PATH: &[&str] = &["v1", "messages"];
pub(crate) const COUNT_TOKENS_PATH: &[&str] = &["v1", "messages", "count_tokens"];
pub(crate) const API_KEY_HEADER: HeaderName = HeaderName::from_static("x-api-key");
pub(crate) const RETRY_AFTER_MS: HeaderName = HeaderName::from_static("retry-after-ms");
pub(crate) const VERSION_HEADER: HeaderName = HeaderName::from_static("anthropic-version");
pub(crate) const BETA_HEADER: HeaderName = HeaderName::from_static("anthropic-beta");
pub(crate) const BETA_SEPARATOR: &str = ",";

pub enum Auth {
    ApiKey(Secret),
    Bearer(Secret),
}

pub struct Config {
    pub base_url: Url,
    pub auth: Auth,
    pub version: ApiVersion,
    pub headers: HeaderMap,
    pub http: HttpClient,
}

impl Config {
    pub fn new(auth: Auth) -> Result<Config, MessagesError> {
        Ok(Config {
            base_url: Url::parse(ANTHROPIC_BASE_URL)?,
            auth,
            version: ApiVersion(ANTHROPIC_VERSION.to_owned()),
            headers: HeaderMap::new(),
            http: HttpClient::builder().build()?,
        })
    }
}

use reqwest::{Client, redirect::Policy, header};
use std::time::Duration;
use thiserror::Error;

#[derive(Debug, Error)]
pub enum FetchError {
  #[error("http error: {0}")]
  Http(#[from] reqwest::Error),

  #[error("browser error: {0}")]
  Browser(String),

  #[error("browser not found")]
  BrowserNotFound,

  #[error("page timeout")]
  PageTimeout,

  #[error("javascript error: {0}")]
  JavaScriptError(String),
}

#[derive(Clone)]
pub struct FetchResult {
  pub url: String, // final URL after redirects
  pub status: u16,
  pub body: String,
  pub content_type: Option<String>,
}

#[async_trait::async_trait]
pub trait Fetcher: Send + Sync {
  async fn get(&self, url: &str) -> Result<FetchResult, FetchError>;
}

#[derive(Clone)]
pub struct ReqwestFetcher {
  client: Client,
}

impl ReqwestFetcher {
  pub fn new(user_agent: &str, timeout: Duration) -> Self {
    // Build realistic browser headers
    let mut headers = header::HeaderMap::new();

    // Accept headers (what content types we accept)
    headers.insert(
      header::ACCEPT,
      "text/html,application/xhtml+xml,application/xml;q=0.9,image/avif,image/webp,image/apng,*/*;q=0.8,application/signed-exchange;v=b3;q=0.7"
        .parse()
        .unwrap(),
    );

    // Accept-Language (prefer English)
    headers.insert(
      header::ACCEPT_LANGUAGE,
      "en-US,en;q=0.9".parse().unwrap(),
    );

    // Accept-Encoding (we support compression)
    headers.insert(
      header::ACCEPT_ENCODING,
      "gzip, deflate, br".parse().unwrap(),
    );

    // DNT (Do Not Track - shows we're privacy-conscious)
    headers.insert(
      header::HeaderName::from_static("dnt"),
      header::HeaderValue::from_static("1"),
    );

    // Upgrade-Insecure-Requests (prefer HTTPS)
    headers.insert(
      header::HeaderName::from_static("upgrade-insecure-requests"),
      header::HeaderValue::from_static("1"),
    );

    // Sec-Fetch headers (Chrome-like behavior)
    headers.insert(
      header::HeaderName::from_static("sec-fetch-dest"),
      header::HeaderValue::from_static("document"),
    );

    headers.insert(
      header::HeaderName::from_static("sec-fetch-mode"),
      header::HeaderValue::from_static("navigate"),
    );

    headers.insert(
      header::HeaderName::from_static("sec-fetch-site"),
      header::HeaderValue::from_static("none"),
    );

    headers.insert(
      header::HeaderName::from_static("sec-fetch-user"),
      header::HeaderValue::from_static("?1"),
    );

    let client = Client::builder()
      .user_agent(user_agent)
      .default_headers(headers)
      .redirect(Policy::limited(10))
      .timeout(timeout)
      .build()
      .expect("client");
    Self { client }
  }
}

#[async_trait::async_trait]
impl Fetcher for ReqwestFetcher {
  async fn get(&self, url: &str) -> Result<FetchResult, FetchError> {
    let resp = self.client.get(url).send().await?;
    let status = resp.status().as_u16();
    let final_url = resp.url().to_string();
    let content_type = resp.headers().get(reqwest::header::CONTENT_TYPE).and_then(|h| h.to_str().ok()).map(|s| s.to_string());
    let body = resp.text().await.unwrap_or_default();

    Ok(FetchResult {
      url: final_url,
      status,
      body,
      content_type,
    })
  }
}
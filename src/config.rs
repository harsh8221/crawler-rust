use std::time::Duration;
use crate::browser_config::BrowserConfig;
use crate::hybrid_fetcher::DetectionStrategy;

#[derive(Clone)]
pub struct CrawlerConfig {
  pub user_agent: String,
  pub start_urls: Vec<String>,
  pub max_pages: usize,
  pub max_depth: usize,
  pub global_concurrency: usize,
  pub per_host_concurrency: usize,
  pub timeout: Duration,
  pub respect_robots: bool,
  pub default_crawl_delay: Duration,
  pub same_domain_only: bool,
  pub enable_browser: bool,
  pub browser_config: Option<BrowserConfig>,
  pub browser_detection: DetectionStrategy,
}

impl Default for CrawlerConfig {
  fn default() -> Self {
    Self {
      user_agent: "RustCrawler/0.1".to_string(),
      start_urls: Vec::new(),
      max_pages: 1000,
      max_depth: 5,
      global_concurrency: 64,
      per_host_concurrency: 6,
      timeout: Duration::from_secs(15),
      respect_robots: true,
      default_crawl_delay: Duration::from_millis(500),
      same_domain_only: false,
      enable_browser: false,
      browser_config: None,
      browser_detection: DetectionStrategy::AlwaysStatic,
    }
  }
}

impl CrawlerConfig {
  pub fn builder() -> CrawlerConfigBuilder {
    CrawlerConfigBuilder::default()
  }
}

#[derive(Clone, Default)]
pub struct CrawlerConfigBuilder {
  user_agent: Option<String>,
  start_urls: Option<Vec<String>>,
  max_pages: Option<usize>,
  max_depth: Option<usize>,
  global_concurrency: Option<usize>,
  per_host_concurrency: Option<usize>,
  timeout: Option<Duration>,
  respect_robots: Option<bool>,
  default_crawl_delay: Option<Duration>,
  same_domain_only: Option<bool>,
  enable_browser: Option<bool>,
  browser_config: Option<BrowserConfig>,
  browser_detection: Option<DetectionStrategy>,
}

impl CrawlerConfigBuilder {
  pub fn user_agent(mut self, user_agent: String) -> Self {
    self.user_agent = Some(user_agent);
    self
  }

  pub fn start_urls(mut self, start_urls: Vec<String>) -> Self {
    self.start_urls = Some(start_urls);
    self
  }

  pub fn max_pages(mut self, max_pages: usize) -> Self {
    self.max_pages = Some(max_pages);
    self
  }

  pub fn max_depth(mut self, max_depth: usize) -> Self {
    self.max_depth = Some(max_depth);
    self
  }

  pub fn global_concurrency(mut self, global_concurrency: usize) -> Self {
    self.global_concurrency = Some(global_concurrency);
    self
  }

  pub fn per_host_concurrency(mut self, per_host_concurrency: usize) -> Self {
    self.per_host_concurrency = Some(per_host_concurrency);
    self
  }

  pub fn timeout(mut self, timeout: Duration) -> Self {
    self.timeout = Some(timeout);
    self
  }

  pub fn respect_robots(mut self, respect_robots: bool) -> Self {
    self.respect_robots = Some(respect_robots);
    self
  }

  pub fn default_crawl_delay(mut self, default_crawl_delay: Duration) -> Self {
    self.default_crawl_delay = Some(default_crawl_delay);
    self
  }

  pub fn same_domain_only(mut self, same_domain_only: bool) -> Self {
    self.same_domain_only = Some(same_domain_only);
    self
  }

  pub fn enable_browser(mut self, enable: bool) -> Self {
    self.enable_browser = Some(enable);
    self
  }

  pub fn browser_config(mut self, config: Option<BrowserConfig>) -> Self {
    self.browser_config = config;
    self
  }

  pub fn browser_detection(mut self, strategy: DetectionStrategy) -> Self {
    self.browser_detection = Some(strategy);
    self
  }

  pub fn build(self) -> CrawlerConfig {
    CrawlerConfig {
      user_agent: self.user_agent.unwrap_or_else(|| "RustCrawler/0.1".into()),
      start_urls: self.start_urls.unwrap_or_default(),
      max_pages: self.max_pages.unwrap_or(1000),
      max_depth: self.max_depth.unwrap_or(5),
      global_concurrency: self.global_concurrency.unwrap_or(64),
      per_host_concurrency: self.per_host_concurrency.unwrap_or(6),
      timeout: self.timeout.unwrap_or(Duration::from_secs(15)),
      respect_robots: self.respect_robots.unwrap_or(true),
      default_crawl_delay: self.default_crawl_delay.unwrap_or(Duration::from_millis(500)),
      same_domain_only: self.same_domain_only.unwrap_or(false),
      enable_browser: self.enable_browser.unwrap_or(false),
      browser_config: self.browser_config,
      browser_detection: self.browser_detection.unwrap_or(DetectionStrategy::AlwaysStatic),
    }
  }
}
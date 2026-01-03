use crate::fetcher::{Fetcher, FetchResult, FetchError, ReqwestFetcher};
use crate::browser_fetcher::BrowserFetcher;
use std::sync::Arc;
use tracing::{info, warn};

/// Strategy for determining when to use browser vs static fetching
#[derive(Clone, Debug)]
pub enum DetectionStrategy {
    /// Always use headless browser
    AlwaysBrowser,
    /// Always use static HTTP fetching
    AlwaysStatic,
    /// Smart detection based on heuristics
    Smart(SmartDetection),
}

/// Configuration for smart detection heuristics
#[derive(Clone, Debug)]
pub struct SmartDetection {
    /// Use browser if SPA frameworks detected (React, Vue, Angular, etc.)
    pub browser_for_spa_frameworks: bool,

    /// Retry with browser if static fetch gets zero links
    pub browser_for_zero_links: bool,

    /// Always use browser for these domains
    pub domain_whitelist: Vec<String>,
}

impl Default for DetectionStrategy {
    fn default() -> Self {
        DetectionStrategy::Smart(SmartDetection {
            browser_for_spa_frameworks: true,
            browser_for_zero_links: true,
            domain_whitelist: vec!["chevrolet.com".to_string()],
        })
    }
}

/// Hybrid fetcher that intelligently chooses between static and browser fetching
pub struct HybridFetcher {
    reqwest: ReqwestFetcher,
    browser: Option<Arc<BrowserFetcher>>,
    detection_strategy: DetectionStrategy,
}

impl HybridFetcher {
    pub fn new(
        reqwest: ReqwestFetcher,
        browser: Option<Arc<BrowserFetcher>>,
        detection_strategy: DetectionStrategy,
    ) -> Self {
        Self {
            reqwest,
            browser,
            detection_strategy,
        }
    }

    /// Check if browser is needed based on detection strategy
    fn needs_browser(
        &self,
        url: &str,
        static_result: &FetchResult,
        strategy: &SmartDetection,
    ) -> bool {
        // Check domain whitelist
        if strategy.domain_whitelist.iter().any(|d| url.contains(d)) {
            return true;
        }

        // Detect SPA frameworks
        if strategy.browser_for_spa_frameworks {
            let body_lower = static_result.body.to_lowercase();
            if body_lower.contains("react")
                || body_lower.contains("vue")
                || body_lower.contains("angular")
                || body_lower.contains("__next") // Next.js
                || body_lower.contains("nuxt")   // Nuxt.js
                || body_lower.contains("_app")   // Next.js app dir
            {
                return true;
            }
        }

        // Check if minimal content (likely JS-rendered)
        if static_result.body.len() < 1000 {
            return true;
        }

        false
    }

    /// Fetch with browser, fallback to static on error
    async fn fetch_with_browser(&self, url: &str) -> Result<FetchResult, FetchError> {
        if let Some(browser) = &self.browser {
            match browser.get(url).await {
                Ok(result) => Ok(result),
                Err(e) => {
                    warn!(
                        "Browser fetch failed for {}: {}, falling back to static",
                        url, e
                    );
                    self.reqwest.get(url).await
                }
            }
        } else {
            // No browser available, use static
            self.reqwest.get(url).await
        }
    }
}

#[async_trait::async_trait]
impl Fetcher for HybridFetcher {
    async fn get(&self, url: &str) -> Result<FetchResult, FetchError> {
        match &self.detection_strategy {
            DetectionStrategy::AlwaysBrowser => self.fetch_with_browser(url).await,
            DetectionStrategy::AlwaysStatic => self.reqwest.get(url).await,
            DetectionStrategy::Smart(strategy) => {
                // Try static first
                let static_result = self.reqwest.get(url).await?;

                // Check if browser is needed
                if self.needs_browser(url, &static_result, strategy) {
                    info!("Detected JS-heavy site, using browser for {}", url);
                    self.fetch_with_browser(url).await
                } else {
                    Ok(static_result)
                }
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::time::Duration;

    #[test]
    fn test_detection_strategy_default() {
        let strategy = DetectionStrategy::default();
        match strategy {
            DetectionStrategy::Smart(s) => {
                assert!(s.browser_for_spa_frameworks);
                assert!(s.browser_for_zero_links);
                assert!(s.domain_whitelist.contains(&"chevrolet.com".to_string()));
            }
            _ => panic!("Expected Smart strategy as default"),
        }
    }

    #[test]
    fn test_needs_browser_domain_whitelist() {
        let reqwest = ReqwestFetcher::new("TestBot/1.0", Duration::from_secs(10));
        let hybrid = HybridFetcher::new(reqwest, None, DetectionStrategy::default());

        let dummy_result = FetchResult {
            url: "https://chevrolet.com".to_string(),
            status: 200,
            body: "Some content".to_string(),
            content_type: Some("text/html".to_string()),
        };

        let strategy = SmartDetection {
            browser_for_spa_frameworks: false,
            browser_for_zero_links: false,
            domain_whitelist: vec!["chevrolet.com".to_string()],
        };

        assert!(hybrid.needs_browser("https://chevrolet.com", &dummy_result, &strategy));
    }

    #[test]
    fn test_needs_browser_spa_detection() {
        let reqwest = ReqwestFetcher::new("TestBot/1.0", Duration::from_secs(10));
        let hybrid = HybridFetcher::new(reqwest, None, DetectionStrategy::default());

        let react_result = FetchResult {
            url: "https://example.com".to_string(),
            status: 200,
            body: "<script>const React = require('react');</script>".to_string(),
            content_type: Some("text/html".to_string()),
        };

        let strategy = SmartDetection {
            browser_for_spa_frameworks: true,
            browser_for_zero_links: false,
            domain_whitelist: vec![],
        };

        assert!(hybrid.needs_browser("https://example.com", &react_result, &strategy));
    }
}

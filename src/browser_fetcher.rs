use crate::browser_config::{BrowserConfig, find_chrome_binary};
use crate::fetcher::{Fetcher, FetchResult, FetchError};
use chromiumoxide::browser::{Browser, BrowserConfig as ChromeConfig};
use chromiumoxide::page::Page;
use futures_util::StreamExt;
use std::sync::Arc;
use tokio::task::JoinHandle;
use tracing::{info, warn, error, debug};

/// Browser-based fetcher using headless Chrome/Chromium
pub struct BrowserFetcher {
    browser: Arc<Browser>,
    config: BrowserConfig,
    _handler: JoinHandle<()>,
}

impl BrowserFetcher {
    /// Create a new browser fetcher instance
    pub async fn new(config: BrowserConfig) -> Result<Self, FetchError> {
        info!("Initializing headless browser...");

        // 1. Find Chrome binary
        let chrome_path = find_chrome_binary(&config)?;
        info!("Using Chrome binary at: {:?}", chrome_path);

        // 2. Build chromiumoxide configuration
        let mut chrome_config_builder = ChromeConfig::builder();

        // Set Chrome executable path
        chrome_config_builder = chrome_config_builder.chrome_executable(chrome_path);

        // Set window size
        chrome_config_builder = chrome_config_builder
            .window_size(config.window_size.0, config.window_size.1);

        // Add command-line arguments
        for arg in &config.chrome_args {
            chrome_config_builder = chrome_config_builder.arg(arg);
        }

        // Headless mode
        if config.headless {
            chrome_config_builder = chrome_config_builder.no_sandbox();
        } else {
            chrome_config_builder = chrome_config_builder.with_head();
        }

        let chrome_config = chrome_config_builder
            .build()
            .map_err(|e| FetchError::Browser(format!("Failed to build Chrome config: {}", e)))?;

        // 3. Launch browser
        info!("Launching browser...");
        let (browser, mut handler) = Browser::launch(chrome_config)
            .await
            .map_err(|e| FetchError::Browser(format!("Failed to launch browser: {}", e)))?;

        info!("Browser launched successfully");

        // 4. Spawn event handler task
        let handler_task = tokio::spawn(async move {
            while let Some(event) = handler.next().await {
                match event {
                    Ok(_) => {
                        // Successfully handled event
                        debug!("Browser event handled");
                    }
                    Err(e) => {
                        error!("Browser event error: {}", e);
                    }
                }
            }
            debug!("Browser event handler terminated");
        });

        Ok(Self {
            browser: Arc::new(browser),
            config,
            _handler: handler_task,
        })
    }

    /// Gracefully shutdown the browser
    pub async fn shutdown(self) -> Result<(), FetchError> {
        info!("Shutting down browser...");

        // Browser will be dropped when Arc goes out of scope
        // chromiumoxide handles cleanup automatically
        self._handler.abort();

        info!("Browser shutdown complete");
        Ok(())
    }

    /// Fetch a page with full rendering
    async fn fetch_page(&self, page: &Page, url: &str) -> Result<(String, u16, String), FetchError> {
        debug!("Navigating to: {}", url);

        // Set user agent (critical for stealth)
        debug!("Setting user agent: {}", &self.config.user_agent);
        page.set_user_agent(&self.config.user_agent)
            .await
            .map_err(|e| FetchError::Browser(format!("Failed to set user agent: {}", e)))?;

        // Inject stealth scripts if enabled (before navigation)
        if self.config.enable_stealth_mode {
            debug!("Injecting stealth scripts to run on page load");
            let stealth_scripts = crate::browser_config::generate_stealth_scripts();

            for (i, script) in stealth_scripts.iter().enumerate() {
                match page.evaluate_on_new_document(script.as_str()).await {
                    Ok(_) => debug!("Stealth script {} registered for on-load injection", i + 1),
                    Err(e) => warn!("Failed to register stealth script {}: {}", i + 1, e),
                }
            }

            // Inject custom scripts if provided
            for (i, script) in self.config.custom_stealth_scripts.iter().enumerate() {
                match page.evaluate_on_new_document(script.as_str()).await {
                    Ok(_) => debug!("Custom stealth script {} registered", i + 1),
                    Err(e) => warn!("Failed to register custom script {}: {}", i + 1, e),
                }
            }
        }

        // 1. Navigate to URL
        page.goto(url)
            .await
            .map_err(|e| FetchError::Browser(format!("Navigation failed: {}", e)))?;

        // Assume 200 status - chromiumoxide doesn't expose HTTP status easily
        let status = 200_u16;
        debug!("Page loaded");

        // 2. Wait for page ready
        page.wait_for_navigation()
            .await
            .map_err(|e| FetchError::Browser(format!("Wait for navigation failed: {}", e)))?;

        // 3. Wait for network idle if configured
        if self.config.wait_for_network_idle {
            debug!("Waiting for network idle...");
            // Sleep instead of network idle (chromiumoxide API limitation)
            tokio::time::sleep(self.config.network_idle_timeout).await;
        }

        // 4. Wait for document.readyState === 'complete'
        let ready_state_script = r#"
            new Promise(resolve => {
                if (document.readyState === 'complete') {
                    resolve();
                } else {
                    window.addEventListener('load', resolve);
                }
            })
        "#;

        let ready_result = page.evaluate(ready_state_script).await;
        if let Err(e) = ready_result {
            warn!("Ready state check failed: {}", e);
        }

        // 5. Additional delay for React/Vue hydration
        debug!("Waiting for JS frameworks to hydrate...");
        tokio::time::sleep(self.config.post_load_delay).await;

        // 6. Get final URL after redirects
        let final_url = page
            .url()
            .await
            .map_err(|e| FetchError::Browser(format!("Failed to get final URL: {}", e)))?
            .unwrap_or_else(|| url.to_string());

        debug!("Final URL: {}", final_url);

        // 7. Get rendered HTML
        let html_script = r#"document.documentElement.outerHTML"#;
        let html = page
            .evaluate(html_script)
            .await
            .map_err(|e| FetchError::JavaScriptError(format!("Failed to get HTML: {}", e)))?
            .into_value::<String>()
            .map_err(|e| FetchError::JavaScriptError(format!("Failed to parse HTML: {}", e)))?;

        debug!("Retrieved {} bytes of rendered HTML", html.len());

        Ok((final_url, status, html))
    }
}

#[async_trait::async_trait]
impl Fetcher for BrowserFetcher {
    async fn get(&self, url: &str) -> Result<FetchResult, FetchError> {
        debug!("Browser fetch requested for: {}", url);

        // 1. Create new page (tab)
        let page = self
            .browser
            .new_page("about:blank")
            .await
            .map_err(|e| FetchError::Browser(format!("Failed to create page: {}", e)))?;

        // 2. Configure page if needed
        if self.config.disable_images {
            debug!("Image loading disabled");
            // Note: Request interception for blocking images would go here
            // This is complex and may require additional setup
        }

        // 3. Fetch with timeout
        let fetch_future = self.fetch_page(&page, url);
        let timeout = self.config.page_load_timeout;

        let result = tokio::time::timeout(timeout, fetch_future).await;

        // 4. CRITICAL: Always close page, even on error
        let close_result = page.close().await;
        if let Err(e) = close_result {
            warn!("Failed to close page: {}", e);
        }

        // 5. Check fetch result
        let (final_url, status, html) = match result {
            Ok(Ok(data)) => data,
            Ok(Err(e)) => return Err(e),
            Err(_) => return Err(FetchError::PageTimeout),
        };

        // 6. Build and return result
        Ok(FetchResult {
            url: final_url,
            status,
            body: html,
            content_type: Some("text/html".to_string()),
        })
    }
}

impl Drop for BrowserFetcher {
    fn drop(&mut self) {
        debug!("BrowserFetcher dropped");
        // Note: Actual cleanup should use shutdown() method
        // This is best-effort cleanup
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[tokio::test]
    #[ignore] // Requires Chrome to be installed
    async fn test_browser_fetch_basic() {
        let config = BrowserConfig::default();
        let fetcher = BrowserFetcher::new(config).await.unwrap();

        let result = fetcher.get("https://example.com").await.unwrap();
        assert_eq!(result.status, 200);
        assert!(result.body.contains("Example Domain"));

        fetcher.shutdown().await.unwrap();
    }

    #[tokio::test]
    #[ignore] // Requires Chrome and network access
    async fn test_javascript_execution() {
        let config = BrowserConfig::default();
        let fetcher = BrowserFetcher::new(config).await.unwrap();

        // Test JS-rendered content
        let result = fetcher
            .get("https://quotes.toscrape.com/js/")
            .await
            .unwrap();
        assert!(result.body.contains("quote"));

        fetcher.shutdown().await.unwrap();
    }

    #[tokio::test]
    #[ignore] // Requires Chrome
    async fn test_page_timeout() {
        let mut config = BrowserConfig::default();
        config.page_load_timeout = std::time::Duration::from_millis(100); // Very short timeout

        let fetcher = BrowserFetcher::new(config).await.unwrap();

        // This should timeout
        let result = fetcher.get("https://example.com").await;
        assert!(matches!(result, Err(FetchError::PageTimeout)));

        fetcher.shutdown().await.unwrap();
    }
}

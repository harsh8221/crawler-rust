use rust_crawler::{
    browser_config::BrowserConfig,
    config::CrawlerConfig,
    crawler,
    hybrid_fetcher::{DetectionStrategy, SmartDetection},
    storage::PageStorage,
};
use std::sync::Arc;
use std::time::Duration;
use tracing::{info, Level};
use tracing_subscriber;

#[tokio::main]
async fn main() -> anyhow::Result<()> {
    // Initialize tracing
    tracing_subscriber::fmt()
        .with_max_level(Level::INFO)
        .init();

    println!("\n🚗 Testing Chevrolet.com with Browser Automation");
    println!("================================================\n");

    // Create browser configuration
    let browser_config = BrowserConfig {
        headless: true,
        disable_images: true,
        wait_for_network_idle: true,
        ..Default::default()
    };

    // Create detection strategy with chevrolet.com whitelisted
    let detection = DetectionStrategy::Smart(SmartDetection {
        browser_for_spa_frameworks: true,
        browser_for_zero_links: true,
        domain_whitelist: vec!["chevrolet.com".to_string()],
    });

    // Create crawler configuration
    let config = CrawlerConfig::builder()
        .user_agent("Mozilla/5.0 (Macintosh; Intel Mac OS X 10_15_7) AppleWebKit/537.36 (KHTML, like Gecko) Chrome/120.0.0.0 Safari/537.36".to_string())
        .start_urls(vec!["https://www.chevrolet.com".to_string()])
        .max_pages(5)  // Small number for testing
        .max_depth(2)
        .global_concurrency(5)
        .per_host_concurrency(2)
        .timeout(Duration::from_secs(30))
        .respect_robots(true)
        .default_crawl_delay(Duration::from_millis(1000))
        .same_domain_only(true)
        .enable_browser(true)
        .browser_config(Some(browser_config))
        .browser_detection(detection)
        .build();

    // Create storage
    let storage = Arc::new(PageStorage::new("test_chevrolet.db")?);

    println!("Starting crawl with browser automation...\n");

    // Run crawler
    crawler::run(config, storage.clone()).await?;

    println!("\n✅ Crawl complete!");
    println!("📊 Checking results...\n");

    // Check results
    let page_count = storage.count_pages()?;
    println!("Total pages crawled: {}", page_count);

    if page_count > 0 {
        let pages = storage.get_all_pages()?;
        for (i, page) in pages.iter().enumerate() {
            println!("\n{}. {}", i + 1, page.title.as_deref().unwrap_or("(No title)"));
            println!("   URL: {}", page.url);
            println!("   Status: {}", page.status_code);
            if let Some(text) = &page.text_content {
                println!("   Text length: {} chars", text.len());
                println!("   Preview: {}...",
                    text.chars().take(100).collect::<String>());
            }
        }
    }

    Ok(())
}

use rust_crawler::{
    browser_config::BrowserConfig,
    config::CrawlerConfig,
    crawler,
    hybrid_fetcher::DetectionStrategy,
    storage::PageStorage,
};
use std::sync::Arc;
use std::time::Duration;
use tracing::Level;
use tracing_subscriber;

#[tokio::main]
async fn main() -> anyhow::Result<()> {
    tracing_subscriber::fmt()
        .with_max_level(Level::INFO)
        .init();

    println!("\n🥷 Stealth Mode Test");
    println!("===================\n");

    // Test 1: Check webdriver detection
    println!("Test 1: Webdriver Detection");
    println!("Testing: https://bot.sannysoft.com/");

    let browser_config = BrowserConfig {
        headless: true,
        enable_stealth_mode: true,  // STEALTH ON
        disable_images: true,
        ..Default::default()
    };

    let config = CrawlerConfig::builder()
        .user_agent("Mozilla/5.0 (Macintosh; Intel Mac OS X 10_15_7) AppleWebKit/537.36 (KHTML, like Gecko) Chrome/120.0.0.0 Safari/537.36".to_string())
        .start_urls(vec!["https://bot.sannysoft.com/".to_string()])
        .max_pages(1)
        .max_depth(1)
        .enable_browser(true)
        .browser_config(Some(browser_config))
        .browser_detection(DetectionStrategy::AlwaysBrowser)
        .build();

    let storage = Arc::new(PageStorage::new("test_stealth.db")?);
    crawler::run(config, storage.clone()).await?;

    let pages = storage.get_all_pages()?;
    if let Some(page) = pages.first() {
        if let Some(text) = &page.text_content {
            println!("\nResults:");
            if text.contains("navigator.webdriver: false") {
                println!("✅ Webdriver detection: PASSED");
            } else {
                println!("❌ Webdriver detection: FAILED");
            }

            if text.contains("window.chrome") {
                println!("✅ Chrome object: PASSED");
            } else {
                println!("❌ Chrome object: FAILED");
            }
        }
    }

    // Test 2: Chevrolet
    println!("\n\nTest 2: Chevrolet.com");
    println!("Testing: https://www.chevrolet.com/");

    let browser_config2 = BrowserConfig {
        headless: true,
        enable_stealth_mode: true,
        disable_images: true,
        wait_for_network_idle: true,
        ..Default::default()
    };

    let config2 = CrawlerConfig::builder()
        .user_agent("Mozilla/5.0 (Macintosh; Intel Mac OS X 10_15_7) AppleWebKit/537.36 (KHTML, like Gecko) Chrome/120.0.0.0 Safari/537.36".to_string())
        .start_urls(vec!["https://www.chevrolet.com/".to_string()])
        .max_pages(3)
        .max_depth(1)
        .enable_browser(true)
        .browser_config(Some(browser_config2))
        .browser_detection(DetectionStrategy::AlwaysBrowser)
        .build();

    let storage2 = Arc::new(PageStorage::new("test_chevrolet_stealth.db")?);
    crawler::run(config2, storage2.clone()).await?;

    let page_count = storage2.count_pages()?;
    let pages2 = storage2.get_all_pages()?;

    println!("\nCrawled {} pages", page_count);
    if let Some(page) = pages2.first() {
        println!("Title: {}", page.title.as_deref().unwrap_or("(none)"));

        if page.title.as_deref() == Some("Site Maintenance") {
            println!("❌ Still showing maintenance page");
            println!("   (May need additional stealth techniques)");
        } else {
            println!("✅ Successfully bypassed detection!");
        }
    }

    Ok(())
}

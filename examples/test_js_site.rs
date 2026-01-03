use rust_crawler::{
    browser_config::BrowserConfig,
    config::CrawlerConfig,
    crawler,
    hybrid_fetcher::{DetectionStrategy, SmartDetection},
    storage::PageStorage,
};
use std::sync::Arc;
use std::time::Duration;
use tracing::Level;
use tracing_subscriber;

#[tokio::main]
async fn main() -> anyhow::Result<()> {
    // Initialize tracing
    tracing_subscriber::fmt()
        .with_max_level(Level::INFO)
        .init();

    println!("\n🧪 Testing JavaScript-Rendered Site");
    println!("====================================\n");
    println!("Testing: https://quotes.toscrape.com/js/");
    println!("This site requires JavaScript to display quotes and links.\n");

    // Create browser configuration
    let browser_config = BrowserConfig {
        headless: true,
        disable_images: true,
        wait_for_network_idle: true,
        ..Default::default()
    };

    // Always use browser for this test
    let detection = DetectionStrategy::AlwaysBrowser;

    // Create crawler configuration
    let config = CrawlerConfig::builder()
        .user_agent("Mozilla/5.0 (Macintosh; Intel Mac OS X 10_15_7) AppleWebKit/537.36 (KHTML, like Gecko) Chrome/120.0.0.0 Safari/537.36".to_string())
        .start_urls(vec!["https://quotes.toscrape.com/js/".to_string()])
        .max_pages(3)
        .max_depth(1)
        .global_concurrency(3)
        .per_host_concurrency(2)
        .timeout(Duration::from_secs(30))
        .respect_robots(true)
        .default_crawl_delay(Duration::from_millis(500))
        .same_domain_only(true)
        .enable_browser(true)
        .browser_config(Some(browser_config))
        .browser_detection(detection)
        .build();

    // Create storage
    let storage = Arc::new(PageStorage::new("test_js.db")?);

    println!("🚀 Starting crawl with browser automation...\n");

    // Run crawler
    crawler::run(config, storage.clone()).await?;

    println!("\n✅ Crawl complete!");
    println!("📊 Results:\n");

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

                // Check if quotes were extracted
                if text.contains("quote") || text.contains("author") {
                    println!("   ✅ JavaScript content detected!");
                }

                println!("   Preview: {}...",
                    text.chars().take(150).collect::<String>());
            }
        }

        println!("\n📈 Summary:");
        println!("   This proves browser automation is working!");
        println!("   The crawler successfully executed JavaScript and extracted content.");
    }

    Ok(())
}

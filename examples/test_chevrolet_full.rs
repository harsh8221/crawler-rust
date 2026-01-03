use rust_crawler::{
    browser_config::BrowserConfig,
    config::CrawlerConfig,
    crawler,
    hybrid_fetcher::DetectionStrategy,
    search::SearchEngine,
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

    println!("\n🚗 Full Chevrolet.com Crawl & Search Test");
    println!("=========================================\n");

    // Configure browser with stealth mode
    let browser_config = BrowserConfig {
        headless: true,
        enable_stealth_mode: true,
        disable_images: true,
        wait_for_network_idle: true,
        ..Default::default()
    };

    // Create crawler configuration for more comprehensive crawl
    let config = CrawlerConfig::builder()
        .user_agent("Mozilla/5.0 (Macintosh; Intel Mac OS X 10_15_7) AppleWebKit/537.36 (KHTML, like Gecko) Chrome/120.0.0.0 Safari/537.36".to_string())
        .start_urls(vec!["https://www.chevrolet.com/".to_string()])
        .max_pages(20)  // Crawl more pages
        .max_depth(2)   // Go deeper
        .global_concurrency(3)
        .per_host_concurrency(2)
        .timeout(Duration::from_secs(30))
        .respect_robots(true)
        .default_crawl_delay(Duration::from_millis(1000))
        .same_domain_only(true)
        .enable_browser(true)
        .browser_config(Some(browser_config))
        .browser_detection(DetectionStrategy::AlwaysBrowser)
        .build();

    // Create storage
    let storage = Arc::new(PageStorage::new("chevrolet_full.db")?);

    println!("🚀 Starting crawl...");
    println!("Target: https://www.chevrolet.com/");
    println!("Max pages: 20");
    println!("Max depth: 2");
    println!("Stealth mode: ON\n");

    // Run crawler
    crawler::run(config, storage.clone()).await?;

    println!("\n✅ Crawl complete!\n");

    // Show crawl statistics
    let page_count = storage.count_pages()?;
    println!("📊 Crawl Statistics:");
    println!("   Total pages crawled: {}", page_count);

    if page_count > 0 {
        let pages = storage.get_all_pages()?;

        println!("\n📄 Pages crawled:");
        for (i, page) in pages.iter().enumerate().take(10) {
            println!("   {}. {}", i + 1, page.title.as_deref().unwrap_or("(No title)"));
            println!("      URL: {}", page.url);
            if let Some(text) = &page.text_content {
                println!("      Content: {} chars", text.len());
            }
        }

        if page_count > 10 {
            println!("   ... and {} more pages", page_count - 10);
        }

        // Build search index
        println!("\n🔍 Building search index...");
        let mut search_engine = SearchEngine::new("chevrolet_full.db")?;
        search_engine.build_index()?;

        let (_, index_stats) = search_engine.stats()?;
        println!("✅ Index built successfully!");
        println!("   Total unique terms: {}", index_stats.total_terms);
        println!("   Total documents: {}", index_stats.total_documents);
        println!("   Average doc length: {:.2} words", index_stats.avg_doc_length);

        // Test searches
        println!("\n🔎 Testing Search Functionality\n");

        let test_queries = vec![
            "SUV",
            "electric",
            "truck",
            "Silverado",
            "price",
        ];

        for query in test_queries {
            println!("Search: \"{}\"", query);
            let results = search_engine.search(query, 3);

            if results.is_empty() {
                println!("   No results found\n");
            } else {
                println!("   Found {} results:", results.len());
                for (i, result) in results.iter().enumerate() {
                    println!("   {}. {} (score: {:.4})",
                        i + 1,
                        result.title.as_deref().unwrap_or("(No title)"),
                        result.score
                    );
                    println!("      {}", result.snippet);
                }
                println!();
            }
        }

        println!("✅ All tests completed successfully!");
    } else {
        println!("❌ No pages were crawled. Check if the site is accessible.");
    }

    Ok(())
}

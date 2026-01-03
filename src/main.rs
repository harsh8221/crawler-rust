use rust_crawler::{
    browser_config::BrowserConfig,
    config::CrawlerConfig,
    crawler,
    hybrid_fetcher::{DetectionStrategy, SmartDetection},
    search::SearchEngine,
    storage::PageStorage,
};
use std::io::{self, Write};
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

    println!("🔍 Rust Search Engine Crawler");
    println!("==============================\n");

    // Print menu
    loop {
        println!("\nChoose an option:");
        println!("1. Crawl websites");
        println!("2. Search indexed content");
        println!("3. View statistics");
        println!("4. Exit");
        print!("\nEnter your choice (1-4): ");
        io::stdout().flush()?;

        let mut choice = String::new();
        io::stdin().read_line(&mut choice)?;

        match choice.trim() {
            "1" => crawl_websites().await?,
            "2" => search_content().await?,
            "3" => view_statistics().await?,
            "4" => {
                println!("Goodbye!");
                break;
            }
            _ => println!("Invalid choice. Please try again."),
        }
    }

    Ok(())
}

async fn crawl_websites() -> anyhow::Result<()> {
    println!("\n📡 Crawl Configuration");
    println!("====================\n");

    // Get seed URLs
    print!("Enter seed URLs (comma-separated): ");
    io::stdout().flush()?;
    let mut urls_input = String::new();
    io::stdin().read_line(&mut urls_input)?;

    let start_urls: Vec<String> = urls_input
        .trim()
        .split(',')
        .map(|s| s.trim().to_string())
        .filter(|s| !s.is_empty())
        .collect();

    if start_urls.is_empty() {
        println!("No URLs provided. Using example.com as default.");
        return Ok(());
    }

    // Get max pages
    print!("Maximum pages to crawl (default: 100): ");
    io::stdout().flush()?;
    let mut max_pages_input = String::new();
    io::stdin().read_line(&mut max_pages_input)?;
    let max_pages = max_pages_input
        .trim()
        .parse::<usize>()
        .unwrap_or(100);

    // Get max depth
    print!("Maximum depth (default: 3): ");
    io::stdout().flush()?;
    let mut max_depth_input = String::new();
    io::stdin().read_line(&mut max_depth_input)?;
    let max_depth = max_depth_input
        .trim()
        .parse::<usize>()
        .unwrap_or(3);

    // Same domain only?
    print!("Crawl same domain only? (y/n, default: y): ");
    io::stdout().flush()?;
    let mut same_domain_input = String::new();
    io::stdin().read_line(&mut same_domain_input)?;
    let same_domain_only = same_domain_input.trim().to_lowercase() != "n";

    // Browser configuration
    print!("\nEnable JavaScript rendering via headless browser? (y/n, default: n): ");
    io::stdout().flush()?;
    let mut browser_input = String::new();
    io::stdin().read_line(&mut browser_input)?;
    let enable_browser = browser_input.trim().to_lowercase() == "y";

    let (browser_config, browser_detection) = if enable_browser {
        println!("\n🌐 Browser Configuration");
        println!("======================");

        // Disable images for performance
        print!("Disable images for faster crawling? (y/n, default: y): ");
        io::stdout().flush()?;
        let mut disable_images_input = String::new();
        io::stdin().read_line(&mut disable_images_input)?;
        let disable_images = disable_images_input.trim().to_lowercase() != "n";

        // Wait for network idle
        print!("Wait for network idle? (y/n, default: y): ");
        io::stdout().flush()?;
        let mut network_idle_input = String::new();
        io::stdin().read_line(&mut network_idle_input)?;
        let wait_for_network_idle = network_idle_input.trim().to_lowercase() != "n";

        // Stealth mode
        print!("Enable stealth mode to bypass bot detection? (y/n, default: y): ");
        io::stdout().flush()?;
        let mut stealth_input = String::new();
        io::stdin().read_line(&mut stealth_input)?;
        let enable_stealth = stealth_input.trim().to_lowercase() != "n";

        if enable_stealth {
            println!("   ✓ Stealth mode enabled (removes webdriver detection)");
        }

        let config = BrowserConfig {
            headless: true,
            disable_images,
            wait_for_network_idle,
            enable_stealth_mode: enable_stealth,
            ..Default::default()
        };

        let detection = DetectionStrategy::Smart(SmartDetection {
            browser_for_spa_frameworks: true,
            browser_for_zero_links: true,
            domain_whitelist: vec!["chevrolet.com".to_string()],
        });

        (Some(config), detection)
    } else {
        (None, DetectionStrategy::AlwaysStatic)
    };

    println!("\n🚀 Starting crawl...\n");

    // Create config
    let config = CrawlerConfig::builder()
        .user_agent("Mozilla/5.0 (Macintosh; Intel Mac OS X 10_15_7) AppleWebKit/537.36 (KHTML, like Gecko) Chrome/120.0.0.0 Safari/537.36".to_string())
        .start_urls(start_urls)
        .max_pages(max_pages)
        .max_depth(max_depth)
        .global_concurrency(10)
        .per_host_concurrency(3)
        .timeout(Duration::from_secs(15))
        .respect_robots(true)
        .default_crawl_delay(Duration::from_millis(500))
        .same_domain_only(same_domain_only)
        .enable_browser(enable_browser)
        .browser_config(browser_config)
        .browser_detection(browser_detection)
        .build();

    // Create storage
    let storage = Arc::new(PageStorage::new("search_engine.db")?);

    // Run crawler
    info!("Starting crawler with config: max_pages={}, max_depth={}", max_pages, max_depth);
    crawler::run(config, storage).await?;

    println!("\n✅ Crawl complete!");
    println!("📊 Building search index...");

    // Build search index
    let mut search_engine = SearchEngine::new("search_engine.db")?;
    search_engine.build_index()?;

    println!("✅ Index built successfully!");

    Ok(())
}

async fn search_content() -> anyhow::Result<()> {
    println!("\n🔎 Search");
    println!("========\n");

    // Initialize search engine
    let mut search_engine = SearchEngine::new("search_engine.db")?;

    // Check if index needs to be built
    let (page_count, _) = search_engine.stats()?;
    if page_count == 0 {
        println!("No pages indexed yet. Please crawl some websites first.");
        return Ok(());
    }

    println!("Building index from {} pages...", page_count);
    search_engine.build_index()?;
    println!("Index ready!\n");

    // Search loop
    loop {
        print!("Enter search query (or 'back' to return): ");
        io::stdout().flush()?;

        let mut query = String::new();
        io::stdin().read_line(&mut query)?;
        let query = query.trim();

        if query.is_empty() {
            continue;
        }

        if query.to_lowercase() == "back" {
            break;
        }

        // Perform search
        let results = search_engine.search(query, 10);

        if results.is_empty() {
            println!("\nNo results found for '{}'.\n", query);
            continue;
        }

        println!("\n📄 Found {} results:\n", results.len());

        for (i, result) in results.iter().enumerate() {
            println!("{}. {}", i + 1, result.title.as_deref().unwrap_or("(No title)"));
            println!("   URL: {}", result.url);
            println!("   Score: {:.4}", result.score);
            println!("   Snippet: {}", result.snippet);
            println!();
        }
    }

    Ok(())
}

async fn view_statistics() -> anyhow::Result<()> {
    println!("\n📊 Statistics");
    println!("============\n");

    let search_engine = SearchEngine::new("search_engine.db")?;
    let (page_count, index_stats) = search_engine.stats()?;

    println!("Total pages crawled: {}", page_count);
    println!("Total unique terms: {}", index_stats.total_terms);
    println!("Total documents indexed: {}", index_stats.total_documents);
    println!("Average document length: {:.2} words", index_stats.avg_doc_length);

    Ok(())
}

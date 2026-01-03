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

    println!("\n🎯 Multi-Site Stealth Mode Test");
    println!("================================\n");

    // Test sites with different characteristics
    let test_sites = vec![
        TestSite {
            name: "Tesla",
            url: "https://www.tesla.com/",
            category: "Automotive (React SPA)",
            expected: "Should see vehicle models",
        },
        TestSite {
            name: "Nike",
            url: "https://www.nike.com/",
            category: "E-commerce (React)",
            expected: "Should see products",
        },
        TestSite {
            name: "Airbnb",
            url: "https://www.airbnb.com/",
            category: "Travel (React)",
            expected: "Should see listings",
        },
        TestSite {
            name: "Medium",
            url: "https://medium.com/",
            category: "Content Platform (React)",
            expected: "Should see articles",
        },
        TestSite {
            name: "Reddit",
            url: "https://www.reddit.com/",
            category: "Social (React)",
            expected: "Should see posts",
        },
    ];

    let mut results = Vec::new();

    for (i, site) in test_sites.iter().enumerate() {
        println!("\n📍 Test {}/{}: {}", i + 1, test_sites.len(), site.name);
        println!("   URL: {}", site.url);
        println!("   Category: {}", site.category);
        println!("   Expectation: {}", site.expected);
        println!("   Testing...");

        let result = test_site(site).await?;
        results.push(result);

        // Brief delay between tests
        tokio::time::sleep(Duration::from_secs(2)).await;
    }

    // Print summary
    println!("\n\n{}", "=".repeat(60));
    println!("📊 Test Summary");
    println!("{}\n", "=".repeat(60));

    let mut passed = 0;
    let mut failed = 0;

    for (i, result) in results.iter().enumerate() {
        let status = if result.success { "✅ PASS" } else { "❌ FAIL" };
        println!("{} {}: {}", status, i + 1, result.site_name);
        println!("   Title: {}", result.title);
        println!("   Content: {} chars", result.content_length);
        println!("   Links: {}", result.links_extracted);

        if result.success {
            println!("   ✓ {}", result.message);
            passed += 1;
        } else {
            println!("   ✗ {}", result.message);
            failed += 1;
        }
        println!();
    }

    println!("{}", "=".repeat(60));
    println!("Results: {} passed, {} failed out of {} sites", passed, failed, test_sites.len());
    println!("{}", "=".repeat(60));

    if passed == test_sites.len() {
        println!("\n🎉 All sites successfully crawled with stealth mode!");
    } else if passed > 0 {
        println!("\n⚠️  Partial success - some sites may have advanced protection");
    } else {
        println!("\n❌ Tests failed - check stealth configuration");
    }

    Ok(())
}

struct TestSite {
    name: &'static str,
    url: &'static str,
    category: &'static str,
    expected: &'static str,
}

struct TestResult {
    site_name: String,
    success: bool,
    title: String,
    content_length: usize,
    links_extracted: usize,
    message: String,
}

async fn test_site(site: &TestSite) -> anyhow::Result<TestResult> {
    // Configure browser with stealth mode
    let browser_config = BrowserConfig {
        headless: true,
        enable_stealth_mode: true,
        disable_images: true,
        wait_for_network_idle: true,
        network_idle_timeout: Duration::from_secs(3),
        post_load_delay: Duration::from_millis(1000),
        page_load_timeout: Duration::from_secs(45),
        ..Default::default()
    };

    // Create crawler configuration
    let config = CrawlerConfig::builder()
        .user_agent("Mozilla/5.0 (Macintosh; Intel Mac OS X 10_15_7) AppleWebKit/537.36 (KHTML, like Gecko) Chrome/120.0.0.0 Safari/537.36".to_string())
        .start_urls(vec![site.url.to_string()])
        .max_pages(1)
        .max_depth(1)
        .global_concurrency(1)
        .per_host_concurrency(1)
        .timeout(Duration::from_secs(45))
        .respect_robots(true)
        .default_crawl_delay(Duration::from_millis(1000))
        .same_domain_only(true)
        .enable_browser(true)
        .browser_config(Some(browser_config))
        .browser_detection(DetectionStrategy::AlwaysBrowser)
        .build();

    // Create unique database for this test
    let db_name = format!("test_{}.db", site.name.to_lowercase().replace(" ", "_"));
    let storage = Arc::new(PageStorage::new(&db_name)?);

    // Run crawler
    match crawler::run(config, storage.clone()).await {
        Ok(_) => {
            // Check results
            let pages = storage.get_all_pages()?;

            if let Some(page) = pages.first() {
                let title = page.title.clone().unwrap_or_else(|| "(No title)".to_string());
                let content_length = page.text_content.as_ref().map(|t| t.len()).unwrap_or(0);

                // Analyze success
                let is_blocked = title.contains("Access Denied")
                    || title.contains("Blocked")
                    || title.contains("Not Found")
                    || title.contains("403")
                    || title.contains("503")
                    || content_length < 100;

                let links = storage.get_all_pages()?
                    .iter()
                    .map(|p| {
                        // Count approximate links from content
                        p.content.matches("href=").count()
                    })
                    .sum::<usize>();

                if is_blocked {
                    Ok(TestResult {
                        site_name: site.name.to_string(),
                        success: false,
                        title,
                        content_length,
                        links_extracted: 0,
                        message: "Appears to be blocked or errored".to_string(),
                    })
                } else {
                    Ok(TestResult {
                        site_name: site.name.to_string(),
                        success: true,
                        title,
                        content_length,
                        links_extracted: links,
                        message: "Successfully accessed with stealth mode".to_string(),
                    })
                }
            } else {
                Ok(TestResult {
                    site_name: site.name.to_string(),
                    success: false,
                    title: "(No page crawled)".to_string(),
                    content_length: 0,
                    links_extracted: 0,
                    message: "No content retrieved".to_string(),
                })
            }
        }
        Err(e) => {
            Ok(TestResult {
                site_name: site.name.to_string(),
                success: false,
                title: "(Error)".to_string(),
                content_length: 0,
                links_extracted: 0,
                message: format!("Crawl error: {}", e),
            })
        }
    }
}

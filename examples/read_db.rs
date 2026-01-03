use rust_crawler::storage::PageStorage;
use std::env;

fn main() -> anyhow::Result<()> {
    // Get database name from command line or use default
    let db_name = env::args()
        .nth(1)
        .unwrap_or_else(|| "search_engine.db".to_string());

    println!("📖 Reading database: {}\n", db_name);

    let storage = PageStorage::new(&db_name)?;

    // Get statistics
    let page_count = storage.count_pages()?;
    println!("📊 Statistics:");
    println!("   Total pages: {}\n", page_count);

    if page_count == 0 {
        println!("❌ No pages found in database.");
        println!("   Run a crawler first to populate data.");
        return Ok(());
    }

    // Get all pages
    let pages = storage.get_all_pages()?;

    println!("📄 Pages:\n");

    for (i, page) in pages.iter().enumerate() {
        println!("{}. {}", i + 1, page.title.as_deref().unwrap_or("(No title)"));
        println!("   URL: {}", page.url);
        println!("   Status: {} | Depth: {} | Crawled: {}",
            page.status_code, page.depth, page.crawled_at);

        if let Some(text) = &page.text_content {
            let preview_len = text.len().min(150);
            let preview: String = text.chars().take(preview_len).collect();
            println!("   Content: {} chars", text.len());
            println!("   Preview: {}{}",
                preview,
                if text.len() > preview_len { "..." } else { "" }
            );
        }

        // Count links in HTML
        let link_count = page.content.matches("href=").count();
        println!("   Approximate links: {}", link_count);

        println!();
    }

    println!("✅ Finished reading {} pages from {}", page_count, db_name);

    Ok(())
}

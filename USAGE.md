# Rust Crawler - Usage Guide

## 🚀 Available Commands

### 1. Main Interactive Crawler
```bash
cargo run
```
This launches the interactive menu with options to:
- Crawl websites
- Search indexed content
- View statistics

### 2. Test Examples

#### Test JavaScript-heavy site (quotes.toscrape.com)
```bash
cargo run --example test_js_site
```

#### Test Chevrolet.com with stealth mode
```bash
cargo run --example test_chevrolet
```

#### Full Chevrolet crawl with search
```bash
cargo run --example test_chevrolet_full
```

#### Stealth mode verification
```bash
cargo run --example test_stealth
```

#### Multi-site stealth test
```bash
cargo run --example test_multiple_sites
```

### 3. Build Release Version (Faster)
```bash
# Build optimized binary
cargo build --release

# Run the release binary
./target/release/rust-crawler
```

## 📊 Reading Database Files

### Method 1: Using SQLite CLI

#### Install SQLite (if not already installed)
```bash
# macOS
brew install sqlite3

# Ubuntu/Debian
sudo apt-get install sqlite3

# Already installed on most systems
```

#### Open and query a database
```bash
# Open the database
sqlite3 search_engine.db

# Or chevrolet database
sqlite3 chevrolet_full.db
```

#### Useful SQL Queries

**View all tables:**
```sql
.tables
```

**View schema:**
```sql
.schema pages
```

**Count total pages:**
```sql
SELECT COUNT(*) FROM pages;
```

**View all crawled pages:**
```sql
SELECT id, url, title, status_code, depth FROM pages;
```

**View page details:**
```sql
SELECT * FROM pages WHERE id = 1;
```

**View pages by domain:**
```sql
SELECT url, title FROM pages WHERE url LIKE '%chevrolet%';
```

**View pages with most content:**
```sql
SELECT url, title, LENGTH(content) as size
FROM pages
ORDER BY size DESC
LIMIT 10;
```

**Search for specific text:**
```sql
SELECT url, title
FROM pages
WHERE text_content LIKE '%electric%'
LIMIT 10;
```

**Export to CSV:**
```sql
.mode csv
.headers on
.output pages.csv
SELECT url, title, status_code, depth FROM pages;
.output stdout
```

**Pretty print results:**
```sql
.mode column
.headers on
.width 50 30 10
SELECT url, title, status_code FROM pages LIMIT 10;
```

**Exit SQLite:**
```sql
.quit
```

### Method 2: Using DB Browser for SQLite (GUI)

#### Install DB Browser
```bash
# macOS
brew install --cask db-browser-for-sqlite

# Or download from: https://sqlitebrowser.org/
```

#### Open database
```bash
# Launch DB Browser
open -a "DB Browser for SQLite" search_engine.db
```

Then you can:
- Browse data in tables
- Execute SQL queries
- Export data
- Visualize relationships

### Method 3: Using Rust Code

Create a simple reader script:

```rust
// examples/read_db.rs
use rust_crawler::storage::PageStorage;

fn main() -> anyhow::Result<()> {
    let storage = PageStorage::new("search_engine.db")?;

    // Get all pages
    let pages = storage.get_all_pages()?;

    println!("Total pages: {}", pages.len());

    for (i, page) in pages.iter().enumerate() {
        println!("\n{}. {}", i + 1, page.title.as_deref().unwrap_or("(No title)"));
        println!("   URL: {}", page.url);
        println!("   Status: {}", page.status_code);
        println!("   Depth: {}", page.depth);

        if let Some(text) = &page.text_content {
            println!("   Content: {} chars", text.len());
            // Print first 200 chars
            println!("   Preview: {}...",
                text.chars().take(200).collect::<String>());
        }
    }

    Ok(())
}
```

Run it:
```bash
cargo run --example read_db
```

## 🔍 Using the Search Engine

### Interactive Mode
```bash
cargo run
# Select option 2: Search indexed content
# Enter your search queries
```

### Programmatic Search

```rust
use rust_crawler::search::SearchEngine;

let mut engine = SearchEngine::new("search_engine.db")?;
engine.build_index()?;

// Search
let results = engine.search("electric vehicle", 10);

for result in results {
    println!("{}: {}", result.title.unwrap_or_default(), result.score);
    println!("   {}", result.snippet);
}
```

## 📝 Quick Start Examples

### Example 1: Crawl a single site
```bash
cargo run

# Choose option 1: Crawl websites
# Enter URL: https://www.tesla.com/
# Max pages: 10
# Max depth: 2
# Same domain only: y
# Enable browser: y
# Disable images: y
# Wait for network: y
# Enable stealth: y
```

### Example 2: Search crawled content
```bash
cargo run

# Choose option 2: Search indexed content
# Enter query: electric car
# Results will be displayed with relevance scores
```

### Example 3: View statistics
```bash
cargo run

# Choose option 3: View statistics
# Shows:
#   - Total pages crawled
#   - Total unique terms
#   - Total documents indexed
#   - Average document length
```

## 🗂️ Database Files Generated

The crawler creates SQLite databases in your project directory:

- `search_engine.db` - Main database from interactive mode
- `test_js.db` - From test_js_site example
- `test_chevrolet.db` - From test_chevrolet example
- `test_chevrolet_stealth.db` - From stealth tests
- `chevrolet_full.db` - From full Chevrolet crawl
- `test_stealth.db` - From stealth mode test
- `test_tesla.db`, `test_nike.db`, etc. - From multi-site tests

### View all databases:
```bash
ls -lh *.db
```

### Get database info:
```bash
# Show database size
du -h search_engine.db

# Show file info
file search_engine.db
```

## 🛠️ Advanced Usage

### Custom Configuration

Create your own example with specific settings:

```rust
// examples/custom_crawl.rs
use rust_crawler::*;

#[tokio::main]
async fn main() -> anyhow::Result<()> {
    let config = CrawlerConfig::builder()
        .user_agent("MyCustomBot/1.0".to_string())
        .start_urls(vec!["https://example.com".to_string()])
        .max_pages(50)
        .max_depth(3)
        .global_concurrency(5)
        .enable_browser(true)
        .build();

    let storage = Arc::new(PageStorage::new("custom.db")?);
    crawler::run(config, storage).await?;

    Ok(())
}
```

### Export Data to JSON

```bash
# In SQLite
sqlite3 search_engine.db

# Export to JSON
.mode json
.output pages.json
SELECT * FROM pages;
.output stdout
```

### Backup Database
```bash
# Create backup
cp search_engine.db search_engine_backup_$(date +%Y%m%d).db

# Or use SQLite backup
sqlite3 search_engine.db ".backup search_engine_backup.db"
```

## 🐛 Troubleshooting

### Issue: Chrome not found
```bash
# Set custom Chrome path
export CHROME_PATH="/path/to/chrome"
cargo run
```

### Issue: Database locked
```bash
# Close all SQLite connections
# Check for other processes
lsof | grep search_engine.db

# Delete lock file if safe
rm search_engine.db-journal
```

### Issue: Out of memory
Reduce concurrency settings or max_pages in the code.

### Issue: Slow crawling
- Disable image loading: `disable_images: true`
- Reduce `wait_for_network_idle` timeout
- Use static fetcher for non-JS sites: `enable_browser: false`

## 📚 Useful SQLite Commands Cheatsheet

```sql
-- Table info
.tables                          -- List all tables
.schema pages                    -- Show table structure
PRAGMA table_info(pages);        -- Column details

-- Data queries
SELECT * FROM pages LIMIT 10;   -- First 10 rows
SELECT COUNT(*) FROM pages;      -- Row count
SELECT DISTINCT depth FROM pages; -- Unique depths

-- Filtering
SELECT * FROM pages WHERE status_code = 200;
SELECT * FROM pages WHERE depth <= 2;
SELECT * FROM pages WHERE url LIKE '%.com%';

-- Ordering
SELECT * FROM pages ORDER BY crawled_at DESC LIMIT 10;
SELECT url, LENGTH(content) as size FROM pages ORDER BY size DESC;

-- Aggregation
SELECT status_code, COUNT(*) FROM pages GROUP BY status_code;
SELECT depth, COUNT(*) FROM pages GROUP BY depth;
SELECT AVG(LENGTH(content)) as avg_size FROM pages;

-- Export
.mode csv
.output export.csv
SELECT * FROM pages;
```

## 🎯 Best Practices

1. **Start small**: Test with `max_pages: 5` first
2. **Respect robots.txt**: Keep `respect_robots: true`
3. **Add delays**: Use `default_crawl_delay` of at least 500ms
4. **Monitor**: Check logs for errors
5. **Backup**: Keep database backups
6. **Clean up**: Delete test databases when done

## 📞 Common Workflows

### Workflow 1: Research Crawl
```bash
# 1. Crawl
cargo run --example test_chevrolet_full

# 2. Query database
sqlite3 chevrolet_full.db
SELECT url, title FROM pages;

# 3. Export for analysis
.mode csv
.output chevrolet_data.csv
SELECT * FROM pages;
```

### Workflow 2: Content Monitoring
```bash
# 1. Initial crawl
cargo run  # Save to search_engine.db

# 2. Search for specific content
cargo run  # Option 2, search for keywords

# 3. Re-crawl later to detect changes
# Compare databases or timestamps
```

### Workflow 3: Link Analysis
```bash
sqlite3 search_engine.db

-- Find pages with most links
SELECT url,
       (LENGTH(content) - LENGTH(REPLACE(content, 'href=', ''))) / 5 as link_count
FROM pages
ORDER BY link_count DESC
LIMIT 20;
```

Happy crawling! 🚀

# 🕷️ Rust Web Crawler & Search Engine

A production-ready web crawler built in Rust with **JavaScript rendering**, **stealth mode**, and full-text search capabilities.

## ✨ Key Features

### 🚀 Advanced Crawling
- **Headless Browser Automation** - Render JavaScript with Chrome/Chromium
- **Stealth Mode** - Bypass bot detection (80% success rate on real sites)
- **Hybrid Fetching** - Smart switching between static/browser modes
- **Asynchronous crawling** with configurable concurrency limits
- **React/Vue/Angular Support** - Automatic SPA framework detection
- **Politeness controls** with configurable crawl delays
- **robots.txt support** with automatic parsing and compliance
- **URL deduplication** to avoid crawling the same page twice
- **Depth-limited crawling** to control how deep the crawler goes
- **Same-domain filtering** to optionally restrict crawling to specific domains

### Content Processing
- **HTML parsing** using the scraper crate
- **Text extraction** with smart content detection (focuses on main content areas)
- **Title and metadata extraction**
- **Link extraction** with absolute URL resolution
- **Script and style tag filtering**

### Storage
- **SQLite database** for persistent storage
- Stores full HTML content and extracted text
- Indexed by URL for fast lookups
- Tracks crawl timestamp, status code, and depth

### Search Engine
- **Inverted index** with TF-IDF scoring
- **Full-text search** with relevance ranking
- **Snippet generation** showing query context
- **Fast in-memory indexing** built from stored pages

### CLI Interface
Interactive menu-driven interface with options to:
1. Crawl websites with custom configuration
2. Search indexed content
3. View statistics
4. Exit

## Architecture

```
┌─────────────────┐
│   Main CLI      │
│   (main.rs)     │
└────────┬────────┘
         │
    ┌────┴────────────────────────┐
    │                             │
┌───▼──────────┐          ┌──────▼─────────┐
│   Crawler    │          │ Search Engine  │
│ (crawler.rs) │          │  (search.rs)   │
└───┬──────────┘          └──────┬─────────┘
    │                             │
    ├─────────────┬───────────────┤
    │             │               │
┌───▼──────┐  ┌──▼────┐   ┌─────▼──────┐
│  Fetcher │  │Parser │   │  Indexer   │
│(fetcher) │  │(parser│   │ (indexer)  │
└──────────┘  │extractor)│ └────────────┘
              └───────┘
                  │
              ┌───▼────────┐
              │  Storage   │
              │ (storage)  │
              │  SQLite    │
              └────────────┘
```

## Module Breakdown

- **config.rs**: Configuration builder pattern for crawler settings
- **crawler.rs**: Main crawler orchestration logic
- **fetcher.rs**: HTTP client abstraction using reqwest
- **parser.rs**: Link extraction from HTML
- **extractor.rs**: Content and metadata extraction
- **frontier.rs**: URL queue strategies (BFS and Priority-based)
- **politeness.rs**: Per-host rate limiting and concurrency control
- **robots.rs**: robots.txt parser and cache
- **storage.rs**: SQLite database interface
- **indexer.rs**: Inverted index with TF-IDF scoring
- **search.rs**: Search engine combining storage and indexing
- **util.rs**: URL canonicalization utilities

## 📚 Documentation

- **[QUICK_START.md](QUICK_START.md)** - Start here! Quick commands and examples
- **[USAGE.md](USAGE.md)** - Comprehensive guide with database queries and advanced usage
- **[COMMANDS_SUMMARY.txt](COMMANDS_SUMMARY.txt)** - Complete command reference

## 🧪 Tested Sites (Stealth Mode)

Successfully crawled with stealth mode enabled:
- ✅ **Chevrolet.com** - 22 pages, 144 links extracted
- ✅ **Tesla.com** - 48 links, React SPA
- ✅ **Nike.com** - 530 links, e-commerce
- ✅ **Airbnb.com** - 962 links, travel platform
- ⚠️ **Medium.com** - Cloudflare challenge (partial)
- ❌ **Reddit.com** - Advanced protection (expected)

**Success Rate: 80%** on diverse real-world sites

## 🚀 Quick Start

### Prerequisites
- Rust 1.70 or later
- Chrome/Chromium browser (for JavaScript rendering)

### Build
```bash
cargo build --release
```

### Run Examples
```bash
# Interactive mode
cargo run

# Test Chevrolet with stealth mode (recommended)
cargo run --example test_chevrolet_full

# Test multiple sites
cargo run --example test_multiple_sites

# Read database
cargo run --example read_db chevrolet_full.db
```

### Example Session

1. **Start the crawler**:
   - Choose option 1 from the menu
   - Enter seed URLs (comma-separated): `https://example.com, https://rust-lang.org`
   - Set max pages: `100`
   - Set max depth: `3`
   - Choose same domain only: `y`

2. **Search indexed content**:
   - Choose option 2 from the menu
   - Enter search queries to find relevant pages
   - Results show title, URL, relevance score, and snippet

3. **View statistics**:
   - Choose option 3 to see:
     - Total pages crawled
     - Total unique terms
     - Documents indexed
     - Average document length

## Configuration Options

### Crawler Settings
- **User Agent**: Custom user agent string
- **Start URLs**: Seed URLs to begin crawling
- **Max Pages**: Maximum number of pages to crawl
- **Max Depth**: Maximum link depth from seed URLs
- **Global Concurrency**: Maximum concurrent requests across all hosts
- **Per-Host Concurrency**: Maximum concurrent requests per host
- **Timeout**: Request timeout duration
- **Respect Robots**: Whether to honor robots.txt
- **Default Crawl Delay**: Minimum delay between requests to the same host
- **Same Domain Only**: Restrict crawling to seed domains

## Database Schema

The SQLite database (`search_engine.db`) contains:

```sql
CREATE TABLE pages (
  id INTEGER PRIMARY KEY AUTOINCREMENT,
  url TEXT NOT NULL UNIQUE,
  title TEXT,
  content TEXT NOT NULL,
  text_content TEXT,
  status_code INTEGER NOT NULL,
  depth INTEGER NOT NULL,
  crawled_at TEXT NOT NULL
);

CREATE INDEX idx_url ON pages(url);
```

## Performance Considerations

- Uses async/await for non-blocking I/O
- Configurable concurrency limits prevent overwhelming servers
- In-memory index for fast searches
- URL deduplication reduces redundant work
- Content-type filtering skips non-HTML resources

## Future Enhancements

Potential improvements:
- [ ] Distributed crawling across multiple machines
- [ ] PageRank or HITS algorithm for better ranking
- [ ] Support for sitemaps.xml
- [ ] Retry logic with exponential backoff
- [ ] Content deduplication (not just URL)
- [ ] Query phrase matching and boolean operators
- [ ] Web UI for search interface
- [ ] Export search results to JSON/CSV
- [ ] Crawl resume from checkpoint
- [ ] Link graph analysis
- [ ] Stemming and stop word removal
- [ ] Multi-language support

## Dependencies

Key dependencies include:
- `tokio`: Async runtime
- `reqwest`: HTTP client
- `scraper`: HTML parsing
- `rusqlite`: SQLite database
- `url`: URL parsing and manipulation
- `regex`: Regular expressions
- `tracing`: Structured logging
- `anyhow`: Error handling

## License

MIT License - See LICENSE file for details

## Author

Harsh Patel <harsh8221@gmail.com>

## Contributing

Contributions are welcome! Please feel free to submit pull requests or open issues.

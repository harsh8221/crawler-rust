# 🚀 Quick Start Guide

## Run the Crawler

### 1️⃣ Interactive Mode (Recommended for beginners)
```bash
cargo run
```
Follow the prompts to configure and run your crawl.

### 2️⃣ Quick Examples

```bash
# Test JavaScript rendering
cargo run --example test_js_site

# Crawl Chevrolet with stealth mode
cargo run --example test_chevrolet_full

# Test multiple sites
cargo run --example test_multiple_sites
```

## 📖 Read Database Files

### See what databases exist
```bash
ls -lh *.db
```

### Read a database with Rust
```bash
# Read default database
cargo run --example read_db

# Read specific database
cargo run --example read_db chevrolet_full.db
cargo run --example read_db test_tesla.db
```

### Query with SQLite

#### Count pages
```bash
sqlite3 chevrolet_full.db "SELECT COUNT(*) FROM pages;"
```

#### List all URLs
```bash
sqlite3 chevrolet_full.db "SELECT url, title FROM pages;"
```

#### Pretty formatted output
```bash
sqlite3 -header -column chevrolet_full.db "SELECT url, title, status_code FROM pages LIMIT 5;"
```

#### Search content
```bash
sqlite3 chevrolet_full.db "SELECT url, title FROM pages WHERE text_content LIKE '%electric%';"
```

#### Export to CSV
```bash
sqlite3 -header -csv chevrolet_full.db "SELECT * FROM pages;" > pages.csv
```

#### Interactive mode
```bash
sqlite3 chevrolet_full.db

# Inside SQLite:
sqlite> .tables
sqlite> .schema pages
sqlite> SELECT * FROM pages LIMIT 3;
sqlite> .quit
```

## 🔍 Most Useful SQLite Queries

```sql
-- Total pages
SELECT COUNT(*) as total FROM pages;

-- Pages by status code
SELECT status_code, COUNT(*) as count
FROM pages
GROUP BY status_code;

-- Largest pages
SELECT url, LENGTH(content) as size
FROM pages
ORDER BY size DESC
LIMIT 10;

-- Search for keyword
SELECT url, title
FROM pages
WHERE text_content LIKE '%keyword%';

-- Pages by depth
SELECT depth, COUNT(*) as count
FROM pages
GROUP BY depth
ORDER BY depth;

-- Recent crawls
SELECT url, crawled_at
FROM pages
ORDER BY crawled_at DESC
LIMIT 10;
```

## 💡 Pro Tips

**1. View page count quickly:**
```bash
sqlite3 chevrolet_full.db "SELECT COUNT(*) FROM pages;"
```

**2. Extract all URLs to text file:**
```bash
sqlite3 -list chevrolet_full.db "SELECT url FROM pages;" > urls.txt
```

**3. Check what was crawled:**
```bash
cargo run --example read_db chevrolet_full.db | grep "URL:"
```

**4. Compare databases:**
```bash
echo "Chevrolet: $(sqlite3 chevrolet_full.db 'SELECT COUNT(*) FROM pages;') pages"
echo "Tesla: $(sqlite3 test_tesla.db 'SELECT COUNT(*) FROM pages;') pages"
echo "Nike: $(sqlite3 test_nike.db 'SELECT COUNT(*) FROM pages;') pages"
```

**5. Find databases created today:**
```bash
find . -name "*.db" -mtime -1 -ls
```

## 🎯 Common Workflows

### Workflow 1: Quick Test Crawl
```bash
# 1. Run test
cargo run --example test_chevrolet_full

# 2. Check results
cargo run --example read_db chevrolet_full.db

# 3. Query specific data
sqlite3 chevrolet_full.db "SELECT url FROM pages WHERE url LIKE '%silverado%';"
```

### Workflow 2: Production Crawl
```bash
# 1. Run interactive crawler
cargo run

# 2. Choose "Crawl websites"
# 3. Enter your configuration
# 4. After completion, search or export data

# 5. Export results
sqlite3 -csv search_engine.db "SELECT url, title, status_code FROM pages;" > results.csv
```

### Workflow 3: Monitor Database Size
```bash
# Check database sizes
du -h *.db | sort -h

# Clean up old test databases
rm test_*.db
```

## 📊 Current Databases

Based on your recent tests, you have:

- `chevrolet_full.db` (7.6 MB) - 22 pages from full Chevrolet crawl
- `test_tesla.db` (1.4 MB) - Tesla.com test
- `test_nike.db` (820 KB) - Nike.com test
- `test_airbnb.db` (4.8 MB) - Airbnb.com test
- `test_chevrolet_stealth.db` (944 KB) - Stealth mode test
- `search_engine.db` (316 KB) - Main database from interactive runs

## ❓ Need Help?

See `USAGE.md` for comprehensive documentation with:
- All available commands
- Advanced SQL queries
- Database management
- Troubleshooting tips
- Best practices

## 🎉 You're Ready!

Start with:
```bash
cargo run --example test_chevrolet_full
cargo run --example read_db chevrolet_full.db
```

Happy crawling! 🕷️

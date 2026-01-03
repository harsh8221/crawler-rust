use rusqlite::{Connection, Result as SqlResult, params};
use chrono::Utc;
use std::sync::{Arc, Mutex};

/// Represents a crawled page stored in the database
#[derive(Debug, Clone)]
pub struct CrawledPage {
  pub id: Option<i64>,
  pub url: String,
  pub title: Option<String>,
  pub content: String,
  pub text_content: Option<String>,
  pub status_code: u16,
  pub depth: usize,
  pub crawled_at: String,
}

/// Storage backend for crawled pages
pub struct PageStorage {
  conn: Arc<Mutex<Connection>>,
}

impl PageStorage {
  pub fn new(db_path: &str) -> SqlResult<Self> {
    let conn = Connection::open(db_path)?;

    conn.execute(
      "CREATE TABLE IF NOT EXISTS pages (
        id INTEGER PRIMARY KEY AUTOINCREMENT,
        url TEXT NOT NULL UNIQUE,
        title TEXT,
        content TEXT NOT NULL,
        text_content TEXT,
        status_code INTEGER NOT NULL,
        depth INTEGER NOT NULL,
        crawled_at TEXT NOT NULL
      )",
      [],
    )?;

    conn.execute(
      "CREATE INDEX IF NOT EXISTS idx_url ON pages(url)",
      [],
    )?;

    Ok(Self {
      conn: Arc::new(Mutex::new(conn)),
    })
  }

  pub fn save_page(&self, page: &CrawledPage) -> SqlResult<i64> {
    let conn = self.conn.lock().unwrap();

    conn.execute(
      "INSERT OR REPLACE INTO pages (url, title, content, text_content, status_code, depth, crawled_at)
       VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7)",
      params![
        &page.url,
        &page.title,
        &page.content,
        &page.text_content,
        page.status_code,
        page.depth,
        &page.crawled_at,
      ],
    )?;

    Ok(conn.last_insert_rowid())
  }

  pub fn get_page_by_url(&self, url: &str) -> SqlResult<Option<CrawledPage>> {
    let conn = self.conn.lock().unwrap();

    let mut stmt = conn.prepare(
      "SELECT id, url, title, content, text_content, status_code, depth, crawled_at
       FROM pages WHERE url = ?1"
    )?;

    let mut rows = stmt.query(params![url])?;

    if let Some(row) = rows.next()? {
      Ok(Some(CrawledPage {
        id: Some(row.get(0)?),
        url: row.get(1)?,
        title: row.get(2)?,
        content: row.get(3)?,
        text_content: row.get(4)?,
        status_code: row.get(5)?,
        depth: row.get(6)?,
        crawled_at: row.get(7)?,
      }))
    } else {
      Ok(None)
    }
  }

  pub fn get_all_pages(&self) -> SqlResult<Vec<CrawledPage>> {
    let conn = self.conn.lock().unwrap();

    let mut stmt = conn.prepare(
      "SELECT id, url, title, content, text_content, status_code, depth, crawled_at
       FROM pages ORDER BY id"
    )?;

    let rows = stmt.query_map([], |row| {
      Ok(CrawledPage {
        id: Some(row.get(0)?),
        url: row.get(1)?,
        title: row.get(2)?,
        content: row.get(3)?,
        text_content: row.get(4)?,
        status_code: row.get(5)?,
        depth: row.get(6)?,
        crawled_at: row.get(7)?,
      })
    })?;

    rows.collect()
  }

  pub fn count_pages(&self) -> SqlResult<i64> {
    let conn = self.conn.lock().unwrap();
    let count: i64 = conn.query_row("SELECT COUNT(*) FROM pages", [], |row| row.get(0))?;
    Ok(count)
  }
}

impl CrawledPage {
  pub fn new(
    url: String,
    title: Option<String>,
    content: String,
    text_content: Option<String>,
    status_code: u16,
    depth: usize,
  ) -> Self {
    Self {
      id: None,
      url,
      title,
      content,
      text_content,
      status_code,
      depth,
      crawled_at: Utc::now().to_rfc3339(),
    }
  }
}

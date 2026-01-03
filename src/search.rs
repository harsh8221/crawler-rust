use crate::indexer::InvertedIndex;
use crate::storage::PageStorage;
use anyhow::Result;

/// Search engine that combines storage and indexing
pub struct SearchEngine {
  storage: PageStorage,
  index: InvertedIndex,
}

/// Search result with snippet
#[derive(Debug, Clone)]
pub struct SearchResult {
  pub url: String,
  pub title: Option<String>,
  pub score: f64,
  pub snippet: String,
}

impl SearchEngine {
  pub fn new(db_path: &str) -> Result<Self> {
    let storage = PageStorage::new(db_path)?;
    let index = InvertedIndex::new();

    Ok(Self { storage, index })
  }

  /// Build the search index from all stored pages
  pub fn build_index(&mut self) -> Result<()> {
    let pages = self.storage.get_all_pages()?;
    self.index.build_from_pages(&pages);
    Ok(())
  }

  /// Search for a query
  pub fn search(&self, query: &str, limit: usize) -> Vec<SearchResult> {
    let results = self.index.search(query, limit);

    results.into_iter().map(|(doc, score)| {
      // Get page from storage for snippet
      let snippet = self.storage.get_page_by_url(&doc.url)
        .ok()
        .flatten()
        .and_then(|page| page.text_content)
        .map(|text| Self::generate_snippet(&text, query, 200))
        .unwrap_or_else(|| "No content available".to_string());

      SearchResult {
        url: doc.url,
        title: doc.title,
        score,
        snippet,
      }
    }).collect()
  }

  /// Generate a snippet from text around the query terms
  fn generate_snippet(text: &str, query: &str, max_len: usize) -> String {
    let query_lower = query.to_lowercase();
    let text_lower = text.to_lowercase();

    // Find first occurrence of any query term
    let query_words: Vec<&str> = query_lower.split_whitespace().collect();
    let mut best_pos = None;

    for word in &query_words {
      if let Some(pos) = text_lower.find(word) {
        best_pos = Some(pos);
        break;
      }
    }

    let pos = best_pos.unwrap_or(0);

    // Calculate snippet range
    let start = if pos > max_len / 2 {
      pos - max_len / 2
    } else {
      0
    };

    let end = std::cmp::min(start + max_len, text.len());

    // Try to start at word boundary
    let start = if start > 0 {
      text[start..].find(' ').map(|i| start + i + 1).unwrap_or(start)
    } else {
      start
    };

    let mut snippet = text[start..end].to_string();

    // Add ellipsis if truncated
    if start > 0 {
      snippet = format!("...{}", snippet);
    }
    if end < text.len() {
      snippet = format!("{}...", snippet);
    }

    snippet
  }

  /// Get index statistics
  pub fn stats(&self) -> Result<(usize, crate::indexer::IndexStats)> {
    let page_count = self.storage.count_pages()? as usize;
    let index_stats = self.index.stats();
    Ok((page_count, index_stats))
  }

  /// Get reference to storage
  pub fn storage(&self) -> &PageStorage {
    &self.storage
  }
}

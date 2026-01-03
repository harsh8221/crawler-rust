use std::collections::HashMap;
use regex::Regex;

/// Represents a document in the index
#[derive(Debug, Clone)]
pub struct Document {
  pub id: String,
  pub url: String,
  pub title: Option<String>,
}

/// Posting in the inverted index (document ID + term frequency)
#[derive(Debug, Clone)]
pub struct Posting {
  pub doc_id: String,
  pub term_freq: usize,
}

/// Inverted index with TF-IDF scoring
pub struct InvertedIndex {
  /// term -> list of postings
  index: HashMap<String, Vec<Posting>>,

  /// document ID -> document metadata
  documents: HashMap<String, Document>,

  /// document ID -> total word count
  doc_lengths: HashMap<String, usize>,

  /// total number of documents
  total_docs: usize,
}

impl InvertedIndex {
  pub fn new() -> Self {
    Self {
      index: HashMap::new(),
      documents: HashMap::new(),
      doc_lengths: HashMap::new(),
      total_docs: 0,
    }
  }

  /// Add a document to the index
  pub fn add_document(&mut self, doc_id: String, url: String, title: Option<String>, text: &str) {
    // Tokenize the text
    let tokens = Self::tokenize(text);

    // Calculate term frequencies
    let mut term_freqs: HashMap<String, usize> = HashMap::new();
    for token in &tokens {
      *term_freqs.entry(token.clone()).or_insert(0) += 1;
    }

    // Add to inverted index
    for (term, freq) in term_freqs {
      self.index.entry(term).or_insert_with(Vec::new).push(Posting {
        doc_id: doc_id.clone(),
        term_freq: freq,
      });
    }

    // Store document metadata
    self.documents.insert(doc_id.clone(), Document {
      id: doc_id.clone(),
      url,
      title,
    });

    // Store document length
    self.doc_lengths.insert(doc_id, tokens.len());
    self.total_docs += 1;
  }

  /// Tokenize text into terms
  fn tokenize(text: &str) -> Vec<String> {
    // Convert to lowercase and split by non-alphanumeric characters
    let re = Regex::new(r"[a-z0-9]+").unwrap();
    let lowercase = text.to_lowercase();

    re.find_iter(&lowercase)
      .map(|m| m.as_str().to_string())
      .filter(|s| s.len() > 2) // Filter out very short words
      .collect()
  }

  /// Search the index with a query
  pub fn search(&self, query: &str, limit: usize) -> Vec<(Document, f64)> {
    let query_terms = Self::tokenize(query);

    if query_terms.is_empty() {
      return Vec::new();
    }

    // Calculate scores for each document
    let mut scores: HashMap<String, f64> = HashMap::new();

    for term in &query_terms {
      if let Some(postings) = self.index.get(term) {
        let idf = self.calculate_idf(postings.len());

        for posting in postings {
          let tf = self.calculate_tf(posting.term_freq, &posting.doc_id);
          let score = tf * idf;
          *scores.entry(posting.doc_id.clone()).or_insert(0.0) += score;
        }
      }
    }

    // Sort by score and return top results
    let mut results: Vec<_> = scores.into_iter().collect();
    results.sort_by(|a, b| b.1.partial_cmp(&a.1).unwrap());

    results.into_iter()
      .take(limit)
      .filter_map(|(doc_id, score)| {
        self.documents.get(&doc_id).map(|doc| (doc.clone(), score))
      })
      .collect()
  }

  /// Calculate term frequency (TF)
  fn calculate_tf(&self, term_freq: usize, doc_id: &str) -> f64 {
    if let Some(&doc_len) = self.doc_lengths.get(doc_id) {
      if doc_len == 0 {
        return 0.0;
      }
      (term_freq as f64) / (doc_len as f64)
    } else {
      0.0
    }
  }

  /// Calculate inverse document frequency (IDF)
  fn calculate_idf(&self, doc_freq: usize) -> f64 {
    if doc_freq == 0 || self.total_docs == 0 {
      return 0.0;
    }
    ((self.total_docs as f64) / (doc_freq as f64)).ln() + 1.0
  }

  /// Get statistics about the index
  pub fn stats(&self) -> IndexStats {
    IndexStats {
      total_documents: self.total_docs,
      total_terms: self.index.len(),
      avg_doc_length: if self.total_docs > 0 {
        self.doc_lengths.values().sum::<usize>() as f64 / self.total_docs as f64
      } else {
        0.0
      },
    }
  }

  /// Build index from storage
  pub fn build_from_pages(&mut self, pages: &[crate::storage::CrawledPage]) {
    for page in pages {
      if let Some(text) = &page.text_content {
        self.add_document(
          page.url.clone(),
          page.url.clone(),
          page.title.clone(),
          text,
        );
      }
    }
  }
}

#[derive(Debug)]
pub struct IndexStats {
  pub total_documents: usize,
  pub total_terms: usize,
  pub avg_doc_length: f64,
}

#[cfg(test)]
mod tests {
  use super::*;

  #[test]
  fn test_tokenize() {
    let tokens = InvertedIndex::tokenize("Hello, World! This is a test.");
    assert!(tokens.contains(&"hello".to_string()));
    assert!(tokens.contains(&"world".to_string()));
    assert!(tokens.contains(&"test".to_string()));
  }

  #[test]
  fn test_add_and_search() {
    let mut index = InvertedIndex::new();

    index.add_document(
      "doc1".to_string(),
      "http://example.com/1".to_string(),
      Some("Test Page".to_string()),
      "The quick brown fox jumps over the lazy dog",
    );

    index.add_document(
      "doc2".to_string(),
      "http://example.com/2".to_string(),
      Some("Another Page".to_string()),
      "The lazy cat sleeps all day",
    );

    let results = index.search("lazy", 10);
    assert_eq!(results.len(), 2);
  }
}

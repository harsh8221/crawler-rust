use scraper::{Html, Selector};

/// Extracted content from an HTML page
#[derive(Debug, Clone)]
pub struct ExtractedContent {
  pub title: Option<String>,
  pub text: String,
  pub meta_description: Option<String>,
  pub headings: Vec<String>,
}

pub trait ContentExtractor: Send + Sync {
  fn extract(&self, html: &str) -> ExtractedContent;
}

pub struct SimpleExtractor;

impl ContentExtractor for SimpleExtractor {
  fn extract(&self, html: &str) -> ExtractedContent {
    let doc = Html::parse_document(html);

    // Extract title
    let title = Self::extract_title(&doc);

    // Extract meta description
    let meta_description = Self::extract_meta_description(&doc);

    // Extract headings
    let headings = Self::extract_headings(&doc);

    // Extract text content
    let text = Self::extract_text(&doc);

    ExtractedContent {
      title,
      text,
      meta_description,
      headings,
    }
  }
}

impl SimpleExtractor {
  fn extract_title(doc: &Html) -> Option<String> {
    let title_sel = Selector::parse("title").ok()?;
    doc.select(&title_sel)
      .next()
      .map(|el| el.text().collect::<String>().trim().to_string())
  }

  fn extract_meta_description(doc: &Html) -> Option<String> {
    let meta_sel = Selector::parse("meta[name='description']").ok()?;
    doc.select(&meta_sel)
      .next()
      .and_then(|el| el.value().attr("content"))
      .map(|s| s.to_string())
  }

  fn extract_headings(doc: &Html) -> Vec<String> {
    let mut headings = Vec::new();

    for tag in &["h1", "h2", "h3", "h4", "h5", "h6"] {
      if let Ok(sel) = Selector::parse(tag) {
        for el in doc.select(&sel) {
          let text = el.text().collect::<String>().trim().to_string();
          if !text.is_empty() {
            headings.push(text);
          }
        }
      }
    }

    headings
  }

  fn extract_text(doc: &Html) -> String {
    // Remove script and style tags
    let mut text_parts = Vec::new();

    // Try to focus on main content areas
    let content_selectors = [
      "article",
      "main",
      "[role='main']",
      ".content",
      "#content",
      "body",
    ];

    let mut found_content = false;

    for selector_str in &content_selectors {
      if let Ok(sel) = Selector::parse(selector_str) {
        if let Some(content_el) = doc.select(&sel).next() {
          // Extract text, skipping scripts and styles
          for node in content_el.descendants() {
            if let Some(text) = node.value().as_text() {
              let text_str = text.trim();
              if !text_str.is_empty() {
                // Check if this text is inside a script or style tag
                let mut is_in_excluded = false;
                for ancestor in node.ancestors() {
                  if let Some(el) = ancestor.value().as_element() {
                    if el.name() == "script" || el.name() == "style" || el.name() == "noscript" {
                      is_in_excluded = true;
                      break;
                    }
                  }
                }
                if !is_in_excluded {
                  text_parts.push(text_str.to_string());
                }
              }
            }
          }
          found_content = true;
          break;
        }
      }
    }

    // If no content area found, extract from entire document
    if !found_content {
      for node in doc.tree.nodes() {
        if let Some(text) = node.value().as_text() {
          let text_str = text.trim();
          if !text_str.is_empty() {
            let mut is_in_excluded = false;
            for ancestor in node.ancestors() {
              if let Some(el) = ancestor.value().as_element() {
                if el.name() == "script" || el.name() == "style" || el.name() == "noscript" {
                  is_in_excluded = true;
                  break;
                }
              }
            }
            if !is_in_excluded {
              text_parts.push(text_str.to_string());
            }
          }
        }
      }
    }

    // Join text parts with spaces and normalize whitespace
    let text = text_parts.join(" ");

    // Normalize whitespace
    text.split_whitespace().collect::<Vec<_>>().join(" ")
  }
}

#[cfg(test)]
mod tests {
  use super::*;

  #[test]
  fn test_extract_title() {
    let html = r#"
      <html>
        <head><title>Test Page</title></head>
        <body>Content</body>
      </html>
    "#;

    let extractor = SimpleExtractor;
    let content = extractor.extract(html);
    assert_eq!(content.title, Some("Test Page".to_string()));
  }

  #[test]
  fn test_extract_text() {
    let html = r#"
      <html>
        <body>
          <h1>Heading</h1>
          <p>This is a paragraph.</p>
          <script>console.log('ignore me');</script>
        </body>
      </html>
    "#;

    let extractor = SimpleExtractor;
    let content = extractor.extract(html);
    assert!(content.text.contains("Heading"));
    assert!(content.text.contains("paragraph"));
    assert!(!content.text.contains("ignore me"));
  }
}

use scraper::{Html, Selector};
use url::Url;

pub trait LinkParser: Send + Sync {
  fn extract_links(&self, base: &Url, html: &str) -> Vec<Url>;
}

pub struct ScraperParser;

impl LinkParser for ScraperParser {
  fn extract_links(&self, base: &Url, html: &str) -> Vec<Url> {
    let mut out = Vec::new();
    let doc = Html::parse_document(html);
    let sel = Selector::parse("a[href]").unwrap();
    for el in doc.select(&sel) {
      if let Some(href) = el.value().attr("href") {
        if let Ok(abs) = base.join(href) {
          // ignore non-http(s)
          if abs.scheme() == "http" || abs.scheme() == "https" {
            out.push(abs);
          }
        }
      }
    }
    out
  }
}
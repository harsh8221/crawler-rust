use crate::fetcher::Fetcher;
use regex::Regex;
use std::collections::HashMap;
use url::Url;

/// Minimal robots policy for a single host
/// Supports:
///   - User-agent: *
///   - Disallow: /path
///   - Allow: /path
///   - Crawl-delay: N
#[derive(Default, Clone)]
pub struct RobotsPolicy {
  pub disallow: Vec<String>,
  pub allow: Vec<String>,
  pub crawl_delay_ms: Option<u64>,
}

impl RobotsPolicy {
  pub fn is_allowed(&self, path: &str) -> bool {
    // naive precedence: if any allow matches prefix -> allowed
    // else if any Disallow matches prefix -> disallowed
    // else allowed
    let allow_hit = self.allow.iter().any(|p| path.starts_with(p));
    if allow_hit { return true; }
    let dis_hit = self.disallow.iter().any(|p| path.starts_with(p));
    !dis_hit
  }
}

/// Cache of host -> policy
pub struct RobotsCache {
  ua: String,
  cache: dashmap::DashMap<String, RobotsPolicy>,
}

impl RobotsCache {
  pub fn new(user_agent: &str) -> Self {
    Self {
      ua: user_agent.to_string(),
      cache: dashmap::DashMap::new(),
    }
  }
  pub fn get(&self, host: &str) -> Option<RobotsPolicy> {
    self.cache.get(host).map(|r| r.clone())
  }

  pub fn insert(&self, host: &str, pol: RobotsPolicy) {
    self.cache.insert(host.to_string(), pol);
  }

  pub async fn load_or_fetch<F: Fetcher + ?Sized>(&self, fetcher: &F, url: &Url) -> RobotsPolicy {
    if let Some(h) = url.host_str() {
      if let Some(p) = self.get(h) { return p; }
      let robots_url = format!("{}://{}/robots.txt", url.scheme(), h);
      if let Ok(res) = fetcher.get(&robots_url).await {
        if res.status < 400 {
          let policy = parse_robots(&self.ua, &res.body);
          self.insert(h, policy.clone());
          return policy;
        }
      }
    }
    RobotsPolicy::default()
  }
}

fn parse_robots(user_agent: &str, text: &str) -> RobotsPolicy {
  // extremely small parser: we consider only UA "*" block, plus optionally our UA block
  // we will merge rules, favoring specific UA over "*"
  // Note: real robots has more precedence rules; this is intentionally lightweight.
  #[derive(Default)]
  struct Block { allow: Vec<String>, disallow: Vec<String>, delay: Option<u64> }
  
  let mut blocks: HashMap<String, Block> = HashMap::new();
  let mut current_uas: Vec<String> = vec![];
  let re_kv = Regex::new(r"(?i)^\s*([a-zA-Z\-]+)\s*:\s*(.+?)\s*$").unwrap();

  for line in text.lines() {
        if let Some(caps) = re_kv.captures(line) {
            let key = caps[1].to_ascii_lowercase();
            let val = caps[2].trim().to_string();
            match key.as_str() {
                "user-agent" => {
                    current_uas.clear();
                    current_uas.push(val.to_ascii_lowercase());
                    blocks.entry(current_uas[0].clone()).or_default();
                }
                "disallow" => {
                    for ua in &current_uas {
                        blocks.entry(ua.clone()).or_default().disallow.push(val.clone());
                    }
                }
                "allow" => {
                    for ua in &current_uas {
                        blocks.entry(ua.clone()).or_default().allow.push(val.clone());
                    }
                }
                "crawl-delay" => {
                    if let Ok(n) = val.parse::<f64>() {
                        let ms = (n * 1000.0) as u64;
                        for ua in &current_uas {
                            blocks.entry(ua.clone()).or_default().delay = Some(ms);
                        }
                    }
                }
                _ => {}
            }
        }
    }

    // choose specific UA first, else "*"
    let mut out = RobotsPolicy::default();
    if let Some(b) = blocks.get(&user_agent.to_ascii_lowercase())
    {
      out.allow = b.allow.clone();
      out.disallow = b.disallow.clone();
      out.crawl_delay_ms = b.delay;
    }
    if let Some(b) = blocks.get("*") {
      // merge star into policy only if we didn't have specific, or to fill gaps
      if out.allow.is_empty() && !b.allow.is_empty() { out.allow = b.allow.clone(); }
      if out.disallow.is_empty() && !b.disallow.is_empty() {
        out.disallow = b.disallow.clone();
      }
      if out.crawl_delay_ms.is_none() {
        out.crawl_delay_ms = b.delay;
      }
    }
    out
}
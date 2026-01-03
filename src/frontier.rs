use std::collections::{BTreeMap, VecDeque, HashSet};
use crate::util::{canonicalize, host_of};
use url::Url;

/// A crawl task (Command-like), enriched with depth & score.
#[derive(Clone, Debug)]
pub struct CrawlTask {
  pub url: Url,
  pub depth: usize,
  pub score: i64, // higher is earlier
}

impl CrawlTask {
  pub fn new(url: Url, depth: usize, score: i64) -> Self { Self { url, depth, score } }
}

/// Strategy for prioritization/policy.
pub trait FrontierStrategy: Send + Sync {
  fn push(&mut self, task: CrawlTask);
  fn pop(&mut self) -> Option<CrawlTask>;
  fn len(&self) -> usize;
}

/// Simple BFS (FIFO) with de-dup.
pub struct BfsFrontier {
  queue: VecDeque<CrawlTask>,
  seen: HashSet<String>,
}

impl BfsFrontier {
  pub fn new() -> Self { Self { queue: VecDeque::new(), seen:HashSet::new()}}
  pub fn insert_seed(&mut self, url: Url) {
    let key = canonicalize(&url);
    if self.seen.insert(key) {
      self.queue.push_back(CrawlTask::new(url, 0, 0));
    }
  }
  pub fn maybe_push(&mut self, url: Url, depth: usize) {
    let key = canonicalize(&url);
    if self.seen.insert(key) {
      self.queue.push_back(CrawlTask::new(url, depth, 0));
    }
  }
}

impl FrontierStrategy for BfsFrontier {
  fn push(&mut self, task: CrawlTask) {
    let key = canonicalize(&task.url);
    if self.seen.insert(key) {
      self.queue.push_back(task);
    }
  }
  fn pop(&mut self) -> Option<CrawlTask> { self.queue.pop_front() }
  fn len(&self) -> usize { self.queue.len() }
}

// Priority Frontier (max-heap emulated by descending keys)
pub struct PriorityFrontier {
  queues: BTreeMap<i64, VecDeque<CrawlTask>>, // score -> bucket
  seen: HashSet<String>,
}

impl PriorityFrontier {
  pub fn new() -> Self { Self { queues: BTreeMap::new(), seen:HashSet::new()}}
  pub fn insert_seed(&mut self, url: Url, score: i64) {
    let key = canonicalize(&url);
    if self.seen.insert(key) {
      self.queues.entry(score).or_default().push_back(CrawlTask::new(url, 0, score));
    }
  }
}

impl FrontierStrategy for PriorityFrontier {
  fn push(&mut self, task: CrawlTask) {
    let key = canonicalize(&task.url);
    if self.seen.insert(key) {
      self.queues.entry(task.score).or_default().push_back(task);
    }
  }
  fn pop(&mut self) -> Option<CrawlTask> {
    let mut last_key = None;
    if let Some((&k, _)) = self.queues.iter().rev().next() {
      last_key = Some(k);
    }
    if let Some(k) = last_key {
      let q = self.queues.get_mut(&k).unwrap();
      let t = q.pop_front();
      if q.is_empty() { self.queues.remove(&k); }
      t
    } else {
      None
    }
  }
  fn len(&self) -> usize { self.queues.values().map(|q| q.len()).sum() }
}

/// Optional domain filter 
pub fn same_domain(seed_hosts: &[String], url: &Url) -> bool {
  if seed_hosts.is_empty() { return true; }
  let h = host_of(url);
  seed_hosts.iter().any(|s| s == &h)
}
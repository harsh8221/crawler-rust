use std::{collections::HashMap, time::{Duration, Instant}};
use tokio::sync::Semaphore;

/// Politeness strategy: controls delay between requests per host.
pub trait Politeness: Send + Sync {
  fn record(&mut self, host: &str);
  fn when_next_allowed(&self, host: &str) -> Instant;
  fn per_host_semaphore(&self, host: &str) -> Option<&Semaphore>;
}

pub struct SimplePoliteness {
  min_delay: Duration,
  last_time: HashMap<String, Instant>,
  per_host_limit: usize,
  semaphores: HashMap<String, Semaphore>,
}

impl SimplePoliteness {
  pub fn new(min_delay: Duration, per_host_limit: usize) -> Self {
    Self {
      min_delay,
      last_time: HashMap::new(),
      per_host_limit,
      semaphores: HashMap::new(),
    }
  }
}

impl Politeness for SimplePoliteness {
  fn record(&mut self, host: &str) {
    self.last_time.insert(host.to_string(), Instant::now());
    self.semaphores.entry(host.to_string()).or_insert_with(||Semaphore::new(self.per_host_limit));
  }

  fn when_next_allowed(&self, host: &str) -> Instant {
    if let Some(t) = self.last_time.get(host) {
      *t + self.min_delay
    } else { 
      Instant::now()
    }
  }

  fn per_host_semaphore(&self, host: &str) -> Option<&Semaphore> {
    self.semaphores.get(host)
  }
}
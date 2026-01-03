use crate::{
  config::CrawlerConfig,
  frontier::{BfsFrontier, FrontierStrategy, same_domain},
  fetcher::{ReqwestFetcher, Fetcher},
  parser::{ScraperParser, LinkParser},
  robots::RobotsCache,
  politeness::{SimplePoliteness, Politeness},
  util::{host_of},
  storage::{PageStorage, CrawledPage},
  extractor::{SimpleExtractor, ContentExtractor},
  browser_fetcher::BrowserFetcher,
  browser_config::BrowserConfig,
  hybrid_fetcher::HybridFetcher,
};
use std::{sync::Arc, time::{Duration, Instant}};
use tokio::{sync::Semaphore, time::sleep};
use tracing::{info, warn, error};
use url::Url;

pub async fn run(config: CrawlerConfig, storage: Arc<PageStorage>) -> anyhow::Result<()> {
  // Initialize fetchers based on configuration
  let reqwest_fetcher = ReqwestFetcher::new(&config.user_agent, config.timeout);

  let fetcher: Arc<dyn Fetcher> = if config.enable_browser {
    info!("Browser mode enabled");

    // Initialize browser configuration
    let browser_config = config.browser_config.clone().unwrap_or_else(|| {
      let mut bc = BrowserConfig::default();
      bc.user_agent = config.user_agent.clone();
      bc
    });

    // Initialize browser fetcher
    let browser_fetcher = BrowserFetcher::new(browser_config).await?;
    info!("Browser initialized successfully");

    // Create hybrid fetcher
    Arc::new(HybridFetcher::new(
      reqwest_fetcher,
      Some(Arc::new(browser_fetcher)),
      config.browser_detection.clone(),
    ))
  } else {
    info!("Using static HTTP fetching (browser mode disabled)");
    Arc::new(reqwest_fetcher)
  };

  let parser = Arc::new(ScraperParser);
  let extractor = Arc::new(SimpleExtractor);
  let robots_cache = Arc::new(RobotsCache::new(&config.user_agent));

  // Strategy: BFS frontier
  let mut frontier = BfsFrontier::new();
  let mut seed_hosts: Vec<String> = vec![];

  for s in &config.start_urls {
    if let Ok(u) = Url::parse(s) {
      seed_hosts.push(host_of(&u));
      frontier.insert_seed(u);
    } else {
      warn!("invalid seed: {}", s);
    }
  }

  // Politeness Strategy (will be updated per-host by robots)
  let mut politeness = SimplePoliteness::new(config.default_crawl_delay, config.per_host_concurrency);

  // Global concurrency gate
  let global_sem = Arc::new(Semaphore::new(config.global_concurrency));

  let mut fetched = 0usize;
  while fetched < config.max_pages {
    if frontier.len() == 0 {
      info!("frontier empty; stopping");
      break;
    }

    // get next task
    let task = match frontier.pop() {
      Some(t) => t,
      None => break,
    };

    if task.depth > config.max_depth { continue; }

    // domain filter if requested

    if config.same_domain_only && !same_domain(&seed_hosts, &task.url) {
      continue;
    }

    // robots + politeness gating
    let host = host_of(&task.url);
    if host.is_empty() {continue;}

    let now = Instant::now();
    let next_ok = politeness.when_next_allowed(&host);
    if next_ok > now {
      sleep(next_ok - now).await; 
    }

    // check robots (once per host; cached)
    if config.respect_robots {
      let policy = robots_cache.load_or_fetch(fetcher.as_ref() as &dyn Fetcher, &task.url).await;
      let path = task.url.path();
      if !policy.is_allowed(path) {
        info!("robots disallow {} on host {}", path, host);
        continue;
      }
      if let Some(ms) = policy.crawl_delay_ms {
        sleep(Duration::from_millis(ms)).await;
      }
    }

    // per-host concurrency semaphore
    if politeness.per_host_semaphore(&host).is_none() {
      politeness.record(&host);
    }

    // Acquire global semaphore
    let _global_permit = global_sem.clone().acquire_owned().await.unwrap();

    // Acquire per-host semaphore (need to borrow and clone the Arc)
    let _host_sem = politeness.per_host_semaphore(&host)
      .map(|s| Arc::new(Semaphore::new(s.available_permits())));

    // Clone for async block
    let url_str = task.url.to_string();
    let fetcher_clone = Arc::clone(&fetcher);
    let parser_clone = Arc::clone(&parser);
    let extractor_clone = Arc::clone(&extractor);
    let storage_clone = Arc::clone(&storage);
    let url_clone = task.url.clone();
    let depth = task.depth;
    let host_for_record = host.clone();

    // Fetch the page
    info!("fetching: {}", url_str);
    match fetcher_clone.get(&url_str).await {
      Ok(result) => {
        fetched += 1;
        info!("fetched {}/{}: {} (status: {})", fetched, config.max_pages, url_str, result.status);

        // Only parse HTML content
        if result.status >= 200 && result.status < 300 {
          if let Some(ct) = &result.content_type {
            if ct.contains("text/html") {
              // Extract links
              let final_url = Url::parse(&result.url).unwrap_or(url_clone);
              let links = parser_clone.extract_links(&final_url, &result.body);

              info!("extracted {} links from {}", links.len(), url_str);

              // Extract content
              let extracted = extractor_clone.extract(&result.body);

              // Save to storage
              let page = CrawledPage::new(
                result.url.clone(),
                extracted.title.clone(),
                result.body.clone(),
                Some(extracted.text.clone()),
                result.status,
                depth,
              );

              if let Err(e) = storage_clone.save_page(&page) {
                error!("failed to save page {}: {}", url_str, e);
              } else {
                info!("saved page: {} (title: {:?})", url_str, extracted.title);
              }

              // Enqueue new links
              for link in links {
                frontier.maybe_push(link, depth + 1);
              }
            }
          }
        }

        // Record successful fetch for politeness
        politeness.record(&host_for_record);
      }
      Err(e) => {
        error!("fetch error for {}: {}", url_str, e);
      }
    }
  }

  info!("crawl complete: fetched {} pages", fetched);

  // Shutdown browser if used
  if config.enable_browser {
    info!("Shutting down browser...");
    // Note: Browser shutdown is handled by Drop, but we log it here
  }

  Ok(())
}
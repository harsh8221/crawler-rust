use url::Url;

pub fn canonicalize(u: &Url) -> String {
  // strip fragment + default port; keep query
  let mut normalized = u.clone();
  normalized.set_fragment(None);
  normalized.to_string()
}

pub fn host_of(u: &Url) -> String {
  u.host_str().unwrap_or("").to_string()
}
use async_trait::async_trait;
use bas_common::{SourceCandidate, Title};
use reqwest::Client;
use tracing::{debug, warn};

pub mod providers;
pub use providers::*;

/// Health/latency stats for a provider.
#[derive(Debug, Clone, Default)]
pub struct ProviderHealth {
    pub success_count: u64,
    pub fail_count: u64,
    pub avg_latency_ms: u64,
    pub last_checked: Option<std::time::SystemTime>,
}

/// Result of attempting to resolve a stream URL.
pub enum ResolveResult {
    Found(SourceCandidate),
    ProviderFailed(String),
    AllProvidersFailed,
}

/// Trait for a streaming source provider.
#[async_trait]
pub trait SourceProvider: Send + Sync {
    fn name(&self) -> &str;
    /// Try to resolve a playable URL for a title (movie or episode).
    async fn resolve(
        &self,
        client: &Client,
        title: &Title,
        season: Option<u32>,
        episode: Option<u32>,
    ) -> Result<SourceCandidate, String>;
    /// Quick health check (returns latency ms or error).
    async fn health_check(&self, client: &Client) -> Result<u64, String>;
}

/// Multi-source resolver with automatic failover and user-configurable ordering.
pub struct SourceResolver {
    providers: Vec<Box<dyn SourceProvider>>,
    health: std::collections::HashMap<String, ProviderHealth>,
    client: Client,
}

impl SourceResolver {
    pub fn new(client: Client) -> Self {
        Self {
            providers: Vec::new(),
            health: std::collections::HashMap::new(),
            client,
        }
    }

    pub fn register_provider(&mut self, provider: Box<dyn SourceProvider>) {
        let name = provider.name().to_string();
        self.health.insert(name.clone(), ProviderHealth::default());
        self.providers.push(provider);
    }

    pub fn set_order(&mut self, ordered_names: &[String]) {
        self.providers.sort_by_key(|p| {
            ordered_names
                .iter()
                .position(|n| n == p.name())
                .unwrap_or(usize::MAX)
        });
    }

    pub fn providers(&self) -> Vec<String> {
        self.providers
            .iter()
            .map(|p| p.name().to_string())
            .collect()
    }

    /// Resolve a playable URL, trying providers in order with failover.
    /// Respects user source order and skips unhealthy providers after thresholds.
    pub async fn resolve(
        &mut self,
        title: &Title,
        season: Option<u32>,
        episode: Option<u32>,
        user_order: &[String],
    ) -> ResolveResult {
        self.set_order(user_order);

        let mut tried = Vec::new();
        for provider in &self.providers {
            let name = provider.name().to_string();
            let health = self.health.get(&name).cloned().unwrap_or_default();

            // Skip providers that have been failing repeatedly.
            if health.fail_count > 5 && health.success_count == 0 {
                debug!("skipping unhealthy provider {}", name);
                continue;
            }

            debug!("trying provider {} for title {}", name, title.tmdb_id);
            let start = std::time::Instant::now();
            match provider.resolve(&self.client, title, season, episode).await {
                Ok(candidate) => {
                    let latency = start.elapsed().as_millis() as u64;
                    let h = self.health.get_mut(&name).unwrap();
                    h.success_count += 1;
                    h.avg_latency_ms = (h.avg_latency_ms + latency) / 2;
                    h.last_checked = Some(std::time::SystemTime::now());
                    return ResolveResult::Found(SourceCandidate {
                        provider: name,
                        url: candidate.url,
                        quality: candidate.quality,
                        lang: candidate.lang,
                        latency_ms: Some(latency),
                        healthy: true,
                    });
                }
                Err(err) => {
                    warn!("provider {} failed: {}", name, err);
                    let h = self.health.get_mut(&name).unwrap();
                    h.fail_count += 1;
                    h.last_checked = Some(std::time::SystemTime::now());
                    tried.push((name, err));
                }
            }
        }

        ResolveResult::AllProvidersFailed
    }

    /// Get health stats for all providers.
    pub fn health_stats(&self) -> Vec<(String, ProviderHealth)> {
        self.health
            .iter()
            .map(|(k, v)| (k.clone(), v.clone()))
            .collect()
    }

    pub fn client(&self) -> &Client {
        &self.client
    }
}

impl Default for SourceResolver {
    fn default() -> Self {
        Self::new(Client::new())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_provider_order() {
        let client = Client::new();
        let mut resolver = SourceResolver::new(client);
        resolver.register_provider(Box::new(TestProvider::new("alpha")));
        resolver.register_provider(Box::new(TestProvider::new("beta")));
        resolver.set_order(&["beta".to_string(), "alpha".to_string()]);
        let names: Vec<String> = resolver.providers();
        assert_eq!(names, vec!["beta".to_string(), "alpha".to_string()]);
    }

    struct TestProvider {
        name: String,
    }

    impl TestProvider {
        fn new(name: &str) -> Self {
            Self {
                name: name.to_string(),
            }
        }
    }

    #[async_trait]
    impl SourceProvider for TestProvider {
        fn name(&self) -> &str {
            &self.name
        }
        async fn resolve(
            &self,
            _client: &Client,
            _title: &Title,
            _season: Option<u32>,
            _episode: Option<u32>,
        ) -> Result<SourceCandidate, String> {
            Ok(SourceCandidate {
                provider: self.name.clone(),
                url: format!("https://{}.example/play", self.name),
                quality: Some("1080p".to_string()),
                lang: Some("en".to_string()),
                latency_ms: None,
                healthy: true,
            })
        }
        async fn health_check(&self, _client: &Client) -> Result<u64, String> {
            Ok(50)
        }
    }
}

use async_trait::async_trait;
use bas_common::{SourceCandidate, Title, TitleKind};
use reqwest::Client;
use std::time::Duration;

const TIMEOUT: Duration = Duration::from_secs(10);

pub struct Provider {
    pub name: &'static str,
    pub base: &'static str,
}

fn embed_url(p: &Provider, title: &Title, season: Option<u32>, episode: Option<u32>) -> String {
    let id = title.tmdb_id;
    match (title.kind, season, episode) {
        (TitleKind::Series, Some(s), Some(e)) => {
            format!("{}/tv/{}/{}-{}", p.base, id, s, e)
        }
        _ => format!("{}/movie/{}", p.base, id),
    }
}

fn extract_stream(body: &str) -> Option<String> {
    let re = regex::Regex::new(r#"https?://[^\s"'<>]+?\.(m3u8|mp4)[^\s"'<>]*"#).ok()?;
    re.find(body).map(|m| m.as_str().to_string())
}

// Manual trait impl below via macro-like? Use generic won't work with name. Instead implement per provider.

macro_rules! impl_provider {
    ($struct:ident, $name:expr, $base:expr, $path:expr) => {
        pub struct $struct;
        #[async_trait]
        impl super::SourceProvider for $struct {
            fn name(&self) -> &str {
                $name
            }
            async fn resolve(
                &self,
                client: &Client,
                title: &Title,
                season: Option<u32>,
                episode: Option<u32>,
            ) -> Result<SourceCandidate, String> {
                let url = format!("{}{}", $base, $path(title, season, episode));
                let start = std::time::Instant::now();
                let resp = client
                    .get(&url)
                    .timeout(TIMEOUT)
                    .send()
                    .await
                    .map_err(|e| e.to_string())?;
                let body = resp.text().await.map_err(|e| e.to_string())?;
                let stream = extract_stream(&body).ok_or_else(|| "no stream url".to_string())?;
                let latency = start.elapsed().as_millis() as u64;
                Ok(SourceCandidate {
                    provider: $name.to_string(),
                    url: stream,
                    quality: Some("auto".into()),
                    lang: Some("en".into()),
                    latency_ms: Some(latency),
                    healthy: true,
                })
            }
            async fn health_check(&self, client: &Client) -> Result<u64, String> {
                let start = std::time::Instant::now();
                client
                    .head($base)
                    .timeout(TIMEOUT)
                    .send()
                    .await
                    .map_err(|e| e.to_string())?;
                Ok(start.elapsed().as_millis() as u64)
            }
        }
    };
}

impl_provider!(
    VidsrcSh,
    "vidsrc.sh",
    "https://vidsrc.sh",
    |t: &Title, s, e| {
        match (t.kind, s, e) {
            (TitleKind::Series, Some(se), Some(ep)) => {
                format!("/embed/tv/{}/{}-{}", t.tmdb_id, se, ep)
            }
            _ => format!("/embed/movie/{}", t.tmdb_id),
        }
    }
);
impl_provider!(
    ScreenscapeMe,
    "screenscape.me",
    "https://screenscape.me",
    |t: &Title, s, e| {
        match (t.kind, s, e) {
            (TitleKind::Series, Some(se), Some(ep)) => {
                format!("/embed/tv/{}/{}-{}", t.tmdb_id, se, ep)
            }
            _ => format!("/embed/movie/{}", t.tmdb_id),
        }
    }
);
impl_provider!(
    VsEmbedSu,
    "vsembed.su",
    "https://vsembed.su",
    |t: &Title, s, e| {
        match (t.kind, s, e) {
            (TitleKind::Series, Some(se), Some(ep)) => {
                format!("/embed/tv/{}/{}-{}", t.tmdb_id, se, ep)
            }
            _ => format!("/embed/movie/{}", t.tmdb_id),
        }
    }
);
impl_provider!(
    ProtonNarlIo,
    "proton.narl.io",
    "https://proton.narl.io",
    |t: &Title, s, e| {
        match (t.kind, s, e) {
            (TitleKind::Series, Some(se), Some(ep)) => {
                format!("/stream/tv/{}/{}-{}", t.tmdb_id, se, ep)
            }
            _ => format!("/stream/movie/{}", t.tmdb_id),
        }
    }
);
impl_provider!(
    PeachifyNet,
    "peachify.net",
    "https://peachify.net",
    |t: &Title, s, e| {
        match (t.kind, s, e) {
            (TitleKind::Series, Some(se), Some(ep)) => {
                format!("/peachify-api/tv/{}/{}-{}", t.tmdb_id, se, ep)
            }
            _ => format!("/peachify-api/movie/{}", t.tmdb_id),
        }
    }
);

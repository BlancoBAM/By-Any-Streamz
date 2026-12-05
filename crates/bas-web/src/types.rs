use bas_common::{Mood, Title, TitleKind};
use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SearchResult {
    pub tmdb_id: u32,
    pub kind: String,
    pub title: String,
    pub overview: Option<String>,
    pub poster_path: Option<String>,
    pub backdrop_path: Option<String>,
    pub release_year: Option<u16>,
    pub rating: Option<f32>,
}

#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct TitleDetail {
    pub tmdb_id: u32,
    pub kind: String,
    pub title: String,
    pub overview: Option<String>,
    pub poster_path: Option<String>,
    pub backdrop_path: Option<String>,
    pub release_year: Option<u16>,
    pub rating: Option<f32>,
    pub runtime: Option<u32>,
    pub genres: Vec<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SourceCandidate {
    pub provider: String,
    pub url: String,
    pub quality: Option<String>,
    pub lang: Option<String>,
    pub latency_ms: Option<u64>,
    pub healthy: bool,
}

#[derive(Debug, Clone)]
pub struct MovieCardData {
    pub tmdb_id: u32,
    pub title: String,
    pub poster_path: Option<String>,
    pub rating: Option<f32>,
    pub release_year: Option<u16>,
    pub kind: TitleKind,
    pub genres: Vec<String>,
}

impl From<&Title> for MovieCardData {
    fn from(title: &Title) -> Self {
        Self {
            tmdb_id: title.tmdb_id,
            title: title.title.clone(),
            poster_path: title.poster_path.clone(),
            rating: title.rating,
            release_year: title.release_year,
            kind: title.kind,
            genres: title.genres.clone(),
        }
    }
}

impl From<&SearchResult> for MovieCardData {
    fn from(result: &SearchResult) -> Self {
        Self {
            tmdb_id: result.tmdb_id,
            title: result.title.clone(),
            poster_path: result.poster_path.clone(),
            rating: result.rating,
            release_year: result.release_year,
            kind: match result.kind.as_str() {
                "movie" => TitleKind::Movie,
                _ => TitleKind::Series,
            },
            genres: vec![],
        }
    }
}

// Watchlist types
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct WatchlistEntry {
    pub tmdb_id: u32,
    pub status: String,
    pub added_at: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct WatchlistRequest {
    pub tmdb_id: u32,
    pub status: Option<String>,
}

// Progress types
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ProgressEntry {
    pub tmdb_id: u32,
    pub season: Option<u32>,
    pub episode: Option<u32>,
    pub position_sec: u64,
    pub duration_sec: Option<u64>,
    pub updated_at: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ProgressRequest {
    pub tmdb_id: u32,
    pub season: Option<u32>,
    pub episode: Option<u32>,
    pub position_sec: u64,
    pub duration_sec: Option<u64>,
}

// Rating types (1-5 stars)
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct RatingEntry {
    pub tmdb_id: u32,
    pub score: u8,
    pub rated_at: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct RatingRequest {
    pub tmdb_id: u32,
    pub score: u8,
}

// Recommendation types
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct RecommendationResponse {
    pub tmdb_id: u32,
    pub kind: String,
    pub title: String,
    pub overview: Option<String>,
    pub poster_path: Option<String>,
    pub backdrop_path: Option<String>,
    pub release_year: Option<u16>,
    pub rating: Option<f32>,
    pub runtime: Option<u32>,
    pub genres: Vec<String>,
    pub reason: String,
    pub reason_type: String,
    pub progress: Option<ContinueProgress>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ContinueProgress {
    pub position_sec: u64,
    pub duration_sec: Option<u64>,
    pub season: Option<u32>,
    pub episode: Option<u32>,
    pub progress_percent: f32,
}

// Trakt types
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct TraktAuthRequest {
    pub code: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct TraktAuthResponse {
    pub success: bool,
    pub message: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct TraktSyncResponse {
    pub synced: u32,
    pub message: String,
}

// Mood types
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct MoodRequest {
    pub mood: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct MoodResponse {
    pub mood: Option<String>,
}

// Auth types
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct AuthRequest {
    pub username: String,
    pub email: Option<String>,
    pub password: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct LoginRequest {
    pub username: String,
    pub password: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct AuthResponse {
    pub success: bool,
    pub message: String,
    pub token: Option<String>,
}

// Source health types
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SourceHealth {
    pub provider: String,
    pub success_count: i64,
    pub fail_count: i64,
    pub avg_latency_ms: i64,
    pub last_checked: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ReorderSourcesRequest {
    pub ordered_sources: Vec<String>,
}

pub const GENRES: &[&str] = &[
    "All", "Action", "Sci-Fi", "Drama", "Crime", "Fantasy", "Horror", "Series",
];

pub const MOODS: &[Mood] = &[
    Mood::Chill,
    Mood::Hype,
    Mood::Scary,
    Mood::FeelGood,
    Mood::Thoughtful,
    Mood::Nostalgic,
];

pub fn poster_url(path: Option<&str>, size: &str) -> String {
    match path {
        Some(p) if !p.is_empty() => format!("https://image.tmdb.org/t/p/{}{}", size, p),
        _ => {
            let _ = size;
            PLACEHOLDER_POSTER.to_string()
        }
    }
}

pub fn backdrop_url(path: Option<&str>) -> String {
    match path {
        Some(p) if !p.is_empty() => format!("https://image.tmdb.org/t/p/w1280{}", p),
        _ => PLACEHOLDER_BACKDROP.to_string(),
    }
}

pub fn format_runtime(minutes: Option<u32>) -> String {
    match minutes {
        Some(m) if m > 0 => {
            let hours = m / 60;
            let mins = m % 60;
            if hours > 0 {
                format!("{}h {}min", hours, mins)
            } else {
                format!("{}min", mins)
            }
        }
        _ => "N/A".to_string(),
    }
}

pub fn format_rating(rating: Option<f32>) -> String {
    match rating {
        Some(r) => format!("{:.1}", r),
        None => "N/A".to_string(),
    }
}

pub fn format_year(year: Option<u16>) -> String {
    year.map(|y| y.to_string())
        .unwrap_or_else(|| "N/A".to_string())
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct TrendingResponse {
    pub movies: Vec<SearchResult>,
    pub tv: Vec<SearchResult>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Genre {
    pub id: u32,
    pub name: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ListResponse {
    pub results: Vec<SearchResult>,
    pub page: u32,
    pub total_pages: u32,
}

/// Client route for a title's detail page ("movie" -> /movie/{id}, anything else -> /tv/{id}).
pub fn detail_href(kind: &str, tmdb_id: u32) -> String {
    if kind == "movie" {
        format!("/movie/{}", tmdb_id)
    } else {
        format!("/tv/{}", tmdb_id)
    }
}

/// Human label for a title kind.
pub fn kind_label(kind: &str) -> &'static str {
    if kind == "movie" { "Movie" } else { "Series" }
}

const PLACEHOLDER_POSTER: &str = "data:image/svg+xml;utf8,%3Csvg xmlns='http://www.w3.org/2000/svg' viewBox='0 0 200 300'%3E%3Crect width='200' height='300' fill='%230a1224'/%3E%3Ctext x='100' y='155' fill='%235a6e96' font-family='sans-serif' font-size='16' text-anchor='middle'%3ENo poster%3C/text%3E%3C/svg%3E";
const PLACEHOLDER_BACKDROP: &str = "data:image/svg+xml;utf8,%3Csvg xmlns='http://www.w3.org/2000/svg' viewBox='0 0 1280 720'%3E%3Crect width='1280' height='720' fill='%23030612'/%3E%3C/svg%3E";

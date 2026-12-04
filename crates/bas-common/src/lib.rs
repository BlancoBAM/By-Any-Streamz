use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};
use uuid::Uuid;

/// Kind of title (movie or series).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum TitleKind {
    Movie,
    Series,
}

/// A media title from TMDB/OMDb.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Title {
    pub tmdb_id: u32,
    pub kind: TitleKind,
    pub title: String,
    pub overview: Option<String>,
    pub poster_path: Option<String>,
    pub backdrop_path: Option<String>,
    pub release_year: Option<u16>,
    pub rating: Option<f32>,
    pub vote_count: Option<u32>,
    pub runtime: Option<u32>, // minutes
    pub genres: Vec<String>,
    pub imdb_id: Option<String>,
}

/// User role.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum UserRole {
    Admin,
    Adult,
    Kids,
}

/// A user account.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct User {
    pub id: Uuid,
    pub username: String,
    pub email: Option<String>,
    pub password_hash: String,
    pub role: UserRole,
    pub parent_pin: Option<String>, // for kids profiles / parental control
    pub trakt_token: Option<String>,
    pub trakt_refresh_token: Option<String>,
    pub trakt_expires_at: Option<DateTime<Utc>>,
    pub created_at: DateTime<Utc>,
}

/// A user profile (kids vs adult).
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Profile {
    pub id: Uuid,
    pub user_id: Uuid,
    pub name: String,
    pub is_kids: bool,
    pub pin: Option<String>,
    pub created_at: DateTime<Utc>,
}

/// Watchlist entry.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct WatchlistEntry {
    pub user_id: Uuid,
    pub tmdb_id: u32,
    pub status: WatchlistStatus,
    pub added_at: DateTime<Utc>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum WatchlistStatus {
    PlanToWatch,
    Watching,
    Completed,
    Dropped,
}

/// Playback progress at episode level.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Progress {
    pub user_id: Uuid,
    pub tmdb_id: u32,
    pub season: Option<u32>,
    pub episode: Option<u32>,
    pub position_sec: u64,
    pub duration_sec: Option<u64>,
    pub updated_at: DateTime<Utc>,
}

/// User rating (1-5 stars).
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Rating {
    pub user_id: Uuid,
    pub tmdb_id: u32,
    pub score: u8, // 1-5
    pub rated_at: DateTime<Utc>,
}

/// Source preference ordering per user/content type.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SourcePref {
    pub user_id: Uuid,
    pub content_type: String, // "movie" | "series"
    pub ordered_sources: Vec<String>,
}

/// Mood for the Mood Picker.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum Mood {
    Chill,
    Hype,
    Scary,
    FeelGood,
    Thoughtful,
    Nostalgic,
}

impl std::fmt::Display for Mood {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Mood::Chill => write!(f, "chill"),
            Mood::Hype => write!(f, "hype"),
            Mood::Scary => write!(f, "scary"),
            Mood::FeelGood => write!(f, "feel-good"),
            Mood::Thoughtful => write!(f, "thoughtful"),
            Mood::Nostalgic => write!(f, "nostalgic"),
        }
    }
}

impl std::str::FromStr for Mood {
    type Err = String;
    fn from_str(s: &str) -> Result<Self, Self::Err> {
        match s.to_lowercase().as_str() {
            "chill" => Ok(Mood::Chill),
            "hype" => Ok(Mood::Hype),
            "scary" => Ok(Mood::Scary),
            "feel-good" => Ok(Mood::FeelGood),
            "thoughtful" => Ok(Mood::Thoughtful),
            "nostalgic" => Ok(Mood::Nostalgic),
            _ => Err(format!("invalid mood: {}", s)),
        }
    }
}

impl std::fmt::Display for UserRole {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            UserRole::Admin => write!(f, "admin"),
            UserRole::Adult => write!(f, "adult"),
            UserRole::Kids => write!(f, "kids"),
        }
    }
}

impl WatchlistStatus {
    pub fn to_db_string(&self) -> &'static str {
        match self {
            WatchlistStatus::PlanToWatch => "plan_to_watch",
            WatchlistStatus::Watching => "watching",
            WatchlistStatus::Completed => "completed",
            WatchlistStatus::Dropped => "dropped",
        }
    }
}

impl std::fmt::Display for WatchlistStatus {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "{}", self.to_db_string())
    }
}

/// A resolved stream source candidate.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SourceCandidate {
    pub provider: String,
    pub url: String,
    pub quality: Option<String>,
    pub lang: Option<String>,
    pub latency_ms: Option<u64>,
    pub healthy: bool,
}

/// Trakt.tv integration types
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct TraktTokenResponse {
    pub access_token: String,
    pub token_type: String,
    pub expires_in: u64,
    pub refresh_token: String,
    pub scope: String,
    pub created_at: u64,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct TraktUser {
    pub username: String,
    pub private: bool,
    pub vip: bool,
    pub vip_ep: bool,
    pub ids: TraktIds,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct TraktIds {
    pub trakt: u64,
    pub slug: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct TraktMovie {
    pub title: String,
    pub year: u16,
    pub ids: TraktMovieIds,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct TraktMovieIds {
    pub trakt: u64,
    pub slug: String,
    pub imdb: Option<String>,
    pub tmdb: Option<u32>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct TraktShow {
    pub title: String,
    pub year: u16,
    pub ids: TraktShowIds,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct TraktShowIds {
    pub trakt: u64,
    pub slug: String,
    pub imdb: Option<String>,
    pub tvdb: Option<u32>,
    pub tmdb: Option<u32>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct TraktEpisode {
    pub season: u32,
    pub number: u32,
    pub title: String,
    pub ids: TraktEpisodeIds,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct TraktEpisodeIds {
    pub trakt: u64,
    pub tvdb: Option<u32>,
    pub imdb: Option<String>,
    pub tmdb: Option<u32>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct TraktWatchlistMovie {
    pub rank: u32,
    pub listed_at: DateTime<Utc>,
    pub movie: TraktMovie,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct TraktWatchlistShow {
    pub rank: u32,
    pub listed_at: DateTime<Utc>,
    pub show: TraktShow,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct TraktRating {
    pub rated_at: DateTime<Utc>,
    pub rating: u8, // 1-10 on Trakt
    pub movie: Option<TraktMovie>,
    pub show: Option<TraktShow>,
    pub episode: Option<TraktEpisode>,
    #[serde(rename = "type")]
    pub rating_type: String, // "movie" | "show" | "episode"
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct TraktProgress {
    pub progress: f32, // 0.0 - 1.0
    pub last_watched_at: DateTime<Utc>,
    pub movie: Option<TraktMovie>,
    pub show: Option<TraktShow>,
    pub episode: Option<TraktEpisode>,
    #[serde(rename = "type")]
    pub progress_type: String, // "movie" | "show" | "episode"
}

/// Recommendation types
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Recommendation {
    pub tmdb_id: u32,
    pub kind: TitleKind,
    pub title: String,
    pub poster_path: Option<String>,
    pub score: f32, // recommendation confidence
    pub reason: RecommendationReason,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub enum RecommendationReason {
    Mood(Mood),
    Genre(String),    // "Based on your high ratings in {genre}"
    SimilarTo(u32),   // "Because you rated {title} highly"
    ContinueWatching, // "Continue watching"
    Trending,         // "Trending now"
}

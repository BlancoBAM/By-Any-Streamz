use serde::{Deserialize, Serialize};
use uuid::Uuid;
use chrono::{DateTime, Utc};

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

/// User rating (1-10).
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Rating {
    pub user_id: Uuid,
    pub tmdb_id: u32,
    pub score: u8,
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

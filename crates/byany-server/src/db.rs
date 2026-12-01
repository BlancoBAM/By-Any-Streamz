use sqlx::sqlite::SqlitePool;
use uuid::Uuid;
use chrono::Utc;

use byany_common::{Title, TitleKind, UserRole, WatchlistStatus};

pub async fn get_user_by_id(db: &SqlitePool, user_id: Uuid) -> Result<Option<UserRow>, sqlx::Error> {
    let id_str = user_id.to_string();
    sqlx::query_as!(
        UserRow,
        "SELECT id, username, email, password_hash, role, parent_pin, trakt_token, created_at FROM users WHERE id = ?",
        id_str
    )
    .fetch_optional(db)
    .await
}

pub async fn get_user_by_username(db: &SqlitePool, username: &str) -> Result<Option<UserRow>, sqlx::Error> {
    sqlx::query_as!(
        UserRow,
        "SELECT id, username, email, password_hash, role, parent_pin, trakt_token, created_at FROM users WHERE username = ?",
        username
    )
    .fetch_optional(db)
    .await
}

#[derive(sqlx::FromRow)]
pub struct UserRow {
    pub id: String,
    pub username: String,
    pub email: Option<String>,
    pub password_hash: String,
    pub role: String,
    pub parent_pin: Option<String>,
    pub trakt_token: Option<String>,
    pub created_at: String,
}

pub async fn get_profiles_for_user(db: &SqlitePool, user_id: Uuid) -> Result<Vec<ProfileRow>, sqlx::Error> {
    let id_str = user_id.to_string();
    sqlx::query_as!(
        ProfileRow,
        "SELECT id, user_id, name, is_kids, pin, created_at FROM profiles WHERE user_id = ?",
        id_str
    )
    .fetch_all(db)
    .await
}

#[derive(sqlx::FromRow)]
pub struct ProfileRow {
    pub id: String,
    pub user_id: String,
    pub name: String,
    pub is_kids: i64,
    pub pin: Option<String>,
    pub created_at: String,
}

pub async fn search_titles(db: &SqlitePool, query: &str) -> Result<Vec<TitleRow>, sqlx::Error> {
    let like_pattern = format!("%{}%", query);
    sqlx::query_as!(
        TitleRow,
        "SELECT tmdb_id, kind, title, overview, poster_path, backdrop_path, release_year, rating, runtime, genres FROM titles WHERE title LIKE ? LIMIT 20",
        like_pattern
    )
    .fetch_all(db)
    .await
}

pub async fn get_title_by_id(db: &SqlitePool, tmdb_id: u32) -> Result<Option<TitleRow>, sqlx::Error> {
    let id = tmdb_id as i64;
    sqlx::query_as!(
        TitleRow,
        "SELECT tmdb_id, kind, title, overview, poster_path, backdrop_path, release_year, rating, runtime, genres FROM titles WHERE tmdb_id = ?",
        id
    )
    .fetch_optional(db)
    .await
}

#[derive(sqlx::FromRow)]
pub struct TitleRow {
    pub tmdb_id: i64,
    pub kind: String,
    pub title: String,
    pub overview: Option<String>,
    pub poster_path: Option<String>,
    pub backdrop_path: Option<String>,
    pub release_year: Option<i64>,
    pub rating: Option<f64>,
    pub runtime: Option<i64>,
    pub genres: String,
}

impl From<TitleRow> for Title {
    fn from(row: TitleRow) -> Self {
        let kind = match row.kind.as_str() {
            "movie" => TitleKind::Movie,
            "series" => TitleKind::Series,
            _ => TitleKind::Movie,
        };
        let genres: Vec<String> = serde_json::from_str(&row.genres).unwrap_or_default();
        Title {
            tmdb_id: row.tmdb_id as u32,
            kind,
            title: row.title,
            overview: row.overview,
            poster_path: row.poster_path,
            backdrop_path: row.backdrop_path,
            release_year: row.release_year.map(|y| y as u16),
            rating: row.rating.map(|r| r as f32),
            vote_count: None,
            runtime: row.runtime.map(|r| r as u32),
            genres,
            imdb_id: None,
        }
    }
}

pub async fn get_watchlist(db: &SqlitePool, user_id: Uuid) -> Result<Vec<WatchlistRow>, sqlx::Error> {
    let id_str = user_id.to_string();
    sqlx::query_as!(
        WatchlistRow,
        "SELECT user_id, tmdb_id, status, added_at FROM watchlist WHERE user_id = ?",
        id_str
    )
    .fetch_all(db)
    .await
}

fn watchlist_status_to_db(status: WatchlistStatus) -> String {
    match status {
        WatchlistStatus::PlanToWatch => "plan_to_watch",
        WatchlistStatus::Watching => "watching",
        WatchlistStatus::Completed => "completed",
        WatchlistStatus::Dropped => "dropped",
    }.to_string()
}

pub async fn add_to_watchlist(db: &SqlitePool, user_id: Uuid, tmdb_id: u32, status: WatchlistStatus) -> Result<(), sqlx::Error> {
    let user_id_str = user_id.to_string();
    let tmdb_id_i64 = tmdb_id as i64;
    let status_str = watchlist_status_to_db(status);
    let added_at = Utc::now().to_rfc3339();
    sqlx::query!(
        "INSERT OR REPLACE INTO watchlist (user_id, tmdb_id, status, added_at) VALUES (?, ?, ?, ?)",
        user_id_str,
        tmdb_id_i64,
        status_str,
        added_at
    )
    .execute(db)
    .await?;
    Ok(())
}

pub async fn remove_from_watchlist(db: &SqlitePool, user_id: Uuid, tmdb_id: u32) -> Result<(), sqlx::Error> {
    let user_id_str = user_id.to_string();
    let tmdb_id_i64 = tmdb_id as i64;
    sqlx::query!(
        "DELETE FROM watchlist WHERE user_id = ? AND tmdb_id = ?",
        user_id_str,
        tmdb_id_i64
    )
    .execute(db)
    .await?;
    Ok(())
}

#[derive(sqlx::FromRow)]
pub struct WatchlistRow {
    pub user_id: String,
    pub tmdb_id: i64,
    pub status: String,
    pub added_at: String,
}

pub async fn update_progress(
    db: &SqlitePool,
    user_id: Uuid,
    tmdb_id: u32,
    season: Option<u32>,
    episode: Option<u32>,
    position_sec: u64,
    duration_sec: Option<u64>,
) -> Result<(), sqlx::Error> {
    let user_id_str = user_id.to_string();
    let tmdb_id_i64 = tmdb_id as i64;
    let season_i64 = season.map(|s| s as i64);
    let episode_i64 = episode.map(|e| e as i64);
    let position_sec_i64 = position_sec as i64;
    let duration_sec_i64 = duration_sec.map(|d| d as i64);
    let updated_at = Utc::now().to_rfc3339();
    sqlx::query!(
        "INSERT INTO progress (user_id, tmdb_id, season, episode, position_sec, duration_sec, updated_at)
         VALUES (?, ?, ?, ?, ?, ?, ?)
         ON CONFLICT(user_id, tmdb_id, season, episode) DO UPDATE SET
           position_sec = excluded.position_sec,
           duration_sec = excluded.duration_sec,
           updated_at = excluded.updated_at",
        user_id_str,
        tmdb_id_i64,
        season_i64,
        episode_i64,
        position_sec_i64,
        duration_sec_i64,
        updated_at
    )
    .execute(db)
    .await?;
    Ok(())
}

pub async fn get_progress(db: &SqlitePool, user_id: Uuid, tmdb_id: u32) -> Result<Vec<ProgressRow>, sqlx::Error> {
    let user_id_str = user_id.to_string();
    let tmdb_id_i64 = tmdb_id as i64;
    sqlx::query_as!(
        ProgressRow,
        "SELECT user_id, tmdb_id, season, episode, position_sec, duration_sec, updated_at FROM progress WHERE user_id = ? AND tmdb_id = ?",
        user_id_str,
        tmdb_id_i64
    )
    .fetch_all(db)
    .await
}

#[derive(sqlx::FromRow)]
pub struct ProgressRow {
    pub user_id: String,
    pub tmdb_id: i64,
    pub season: Option<i64>,
    pub episode: Option<i64>,
    pub position_sec: i64,
    pub duration_sec: Option<i64>,
    pub updated_at: String,
}

pub async fn add_rating(db: &SqlitePool, user_id: Uuid, tmdb_id: u32, score: u8) -> Result<(), sqlx::Error> {
    if score < 1 || score > 10 {
        return Err(sqlx::Error::Protocol("Rating must be between 1 and 10".into()));
    }
    let user_id_str = user_id.to_string();
    let tmdb_id_i64 = tmdb_id as i64;
    let score_i64 = score as i64;
    let rated_at = Utc::now().to_rfc3339();
    sqlx::query!(
        "INSERT OR REPLACE INTO ratings (user_id, tmdb_id, score, rated_at) VALUES (?, ?, ?, ?)",
        user_id_str,
        tmdb_id_i64,
        score_i64,
        rated_at
    )
    .execute(db)
    .await?;
    Ok(())
}

pub async fn get_rating(db: &SqlitePool, user_id: Uuid, tmdb_id: u32) -> Result<Option<RatingRow>, sqlx::Error> {
    let user_id_str = user_id.to_string();
    let tmdb_id_i64 = tmdb_id as i64;
    sqlx::query_as!(
        RatingRow,
        "SELECT user_id, tmdb_id, score, rated_at FROM ratings WHERE user_id = ? AND tmdb_id = ?",
        user_id_str,
        tmdb_id_i64
    )
    .fetch_optional(db)
    .await
}

#[derive(sqlx::FromRow)]
pub struct RatingRow {
    pub user_id: String,
    pub tmdb_id: i64,
    pub score: i64,
    pub rated_at: String,
}

pub async fn get_source_prefs(db: &SqlitePool, user_id: Uuid, content_type: &str) -> Result<Option<SourcePrefRow>, sqlx::Error> {
    let user_id_str = user_id.to_string();
    sqlx::query_as!(
        SourcePrefRow,
        "SELECT user_id, content_type, ordered_sources FROM source_prefs WHERE user_id = ? AND content_type = ?",
        user_id_str,
        content_type
    )
    .fetch_optional(db)
    .await
}

pub async fn set_source_prefs(db: &SqlitePool, user_id: Uuid, content_type: &str, ordered_sources: Vec<String>) -> Result<(), sqlx::Error> {
    let user_id_str = user_id.to_string();
    let json = serde_json::to_string(&ordered_sources).unwrap_or_else(|_| "[]".to_string());
    sqlx::query!(
        "INSERT OR REPLACE INTO source_prefs (user_id, content_type, ordered_sources) VALUES (?, ?, ?)",
        user_id_str,
        content_type,
        json
    )
    .execute(db)
    .await?;
    Ok(())
}

#[derive(sqlx::FromRow)]
pub struct SourcePrefRow {
    pub user_id: String,
    pub content_type: String,
    pub ordered_sources: String,
}

pub async fn get_source_health(db: &SqlitePool) -> Result<Vec<SourceHealthRow>, sqlx::Error> {
    sqlx::query_as!(
        SourceHealthRow,
        "SELECT provider, success_count, fail_count, avg_latency_ms, last_checked FROM source_health"
    )
    .fetch_all(db)
    .await
}

pub async fn update_source_health(
    db: &SqlitePool,
    provider: &str,
    success: bool,
    latency_ms: u64,
) -> Result<(), sqlx::Error> {
    let success_i64 = if success { 1 } else { 0 };
    let fail_i64 = if success { 0 } else { 1 };
    let latency_ms_i64 = latency_ms as i64;
    let now = Utc::now().to_rfc3339();
    sqlx::query!(
        "INSERT INTO source_health (provider, success_count, fail_count, avg_latency_ms, last_checked)
         VALUES (?, ?, ?, ?, ?)
         ON CONFLICT(provider) DO UPDATE SET
           success_count = success_count + ?,
           fail_count = fail_count + ?,
           avg_latency_ms = (avg_latency_ms + ?) / 2,
           last_checked = ?",
        provider,
        success_i64,
        fail_i64,
        latency_ms_i64,
        now,
        success_i64,
        fail_i64,
        latency_ms_i64,
        now
    )
    .execute(db)
    .await?;
    Ok(())
}

#[derive(sqlx::FromRow)]
pub struct SourceHealthRow {
    pub provider: String,
    pub success_count: i64,
    pub fail_count: i64,
    pub avg_latency_ms: i64,
    pub last_checked: Option<String>,
}
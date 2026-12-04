use chrono::{DateTime, Utc};
use sqlx::sqlite::SqlitePool;
use std::str::FromStr;
use uuid::Uuid;

use bas_common::{
    Mood, Progress, Rating, Title, TitleKind, TraktTokenResponse, UserRole, WatchlistStatus,
};

pub async fn get_user_by_id(
    db: &SqlitePool,
    user_id: Uuid,
) -> Result<Option<UserRow>, sqlx::Error> {
    let id_str = user_id.to_string();
    sqlx::query_as::<_, UserRow>(
        "SELECT id, username, email, password_hash, role, parent_pin, trakt_token, trakt_refresh_token, trakt_expires_at, created_at FROM users WHERE id = ?",
    )
    .bind(id_str)
    .fetch_optional(db)
    .await
}

pub async fn get_user_by_username(
    db: &SqlitePool,
    username: &str,
) -> Result<Option<UserRow>, sqlx::Error> {
    sqlx::query_as::<_, UserRow>(
        "SELECT id, username, email, password_hash, role, parent_pin, trakt_token, trakt_refresh_token, trakt_expires_at, created_at FROM users WHERE username = ?",
    )
    .bind(username)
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
    pub trakt_refresh_token: Option<String>,
    pub trakt_expires_at: Option<String>,
    pub created_at: String,
}

pub async fn get_profiles_for_user(
    db: &SqlitePool,
    user_id: Uuid,
) -> Result<Vec<ProfileRow>, sqlx::Error> {
    let id_str = user_id.to_string();
    sqlx::query_as::<_, ProfileRow>(
        "SELECT id, user_id, name, is_kids, pin, created_at FROM profiles WHERE user_id = ?",
    )
    .bind(id_str)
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
    sqlx::query_as::<_, TitleRow>(
        "SELECT tmdb_id, kind, title, overview, poster_path, backdrop_path, release_year, rating, runtime, genres FROM titles WHERE title LIKE ? LIMIT 20",
    )
    .bind(like_pattern)
    .fetch_all(db)
    .await
}

pub async fn get_title_by_id(
    db: &SqlitePool,
    tmdb_id: u32,
) -> Result<Option<TitleRow>, sqlx::Error> {
    let id = tmdb_id as i64;
    sqlx::query_as::<_, TitleRow>(
        "SELECT tmdb_id, kind, title, overview, poster_path, backdrop_path, release_year, rating, runtime, genres FROM titles WHERE tmdb_id = ?",
    )
    .bind(id)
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

pub async fn get_watchlist(
    db: &SqlitePool,
    user_id: Uuid,
) -> Result<Vec<WatchlistRow>, sqlx::Error> {
    let id_str = user_id.to_string();
    sqlx::query_as::<_, WatchlistRow>(
        "SELECT user_id, tmdb_id, status, added_at FROM watchlist WHERE user_id = ?",
    )
    .bind(id_str)
    .fetch_all(db)
    .await
}

fn watchlist_status_to_db(status: WatchlistStatus) -> String {
    status.to_db_string().to_string()
}

pub async fn add_to_watchlist(
    db: &SqlitePool,
    user_id: Uuid,
    tmdb_id: u32,
    status: WatchlistStatus,
) -> Result<(), sqlx::Error> {
    let user_id_str = user_id.to_string();
    let tmdb_id_i64 = tmdb_id as i64;
    let status_str = watchlist_status_to_db(status);
    let added_at = Utc::now().to_rfc3339();
    sqlx::query(
        "INSERT OR REPLACE INTO watchlist (user_id, tmdb_id, status, added_at) VALUES (?, ?, ?, ?)",
    )
    .bind(user_id_str)
    .bind(tmdb_id_i64)
    .bind(status_str)
    .bind(added_at)
    .execute(db)
    .await?;
    Ok(())
}

pub async fn remove_from_watchlist(
    db: &SqlitePool,
    user_id: Uuid,
    tmdb_id: u32,
) -> Result<(), sqlx::Error> {
    let user_id_str = user_id.to_string();
    let tmdb_id_i64 = tmdb_id as i64;
    sqlx::query("DELETE FROM watchlist WHERE user_id = ? AND tmdb_id = ?")
        .bind(user_id_str)
        .bind(tmdb_id_i64)
        .execute(db)
        .await?;
    Ok(())
}

pub async fn get_watchlist_entry(
    db: &SqlitePool,
    user_id: Uuid,
    tmdb_id: u32,
) -> Result<Option<WatchlistRow>, sqlx::Error> {
    let user_id_str = user_id.to_string();
    let tmdb_id_i64 = tmdb_id as i64;
    sqlx::query_as::<_, WatchlistRow>(
        "SELECT user_id, tmdb_id, status, added_at FROM watchlist WHERE user_id = ? AND tmdb_id = ?",
    )
    .bind(user_id_str)
    .bind(tmdb_id_i64)
    .fetch_optional(db)
    .await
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
    sqlx::query(
        "INSERT INTO progress (user_id, tmdb_id, season, episode, position_sec, duration_sec, updated_at)
         VALUES (?, ?, ?, ?, ?, ?, ?)
         ON CONFLICT(user_id, tmdb_id, season, episode) DO UPDATE SET
           position_sec = excluded.position_sec,
           duration_sec = excluded.duration_sec,
           updated_at = excluded.updated_at",
    )
    .bind(user_id_str)
    .bind(tmdb_id_i64)
    .bind(season_i64)
    .bind(episode_i64)
    .bind(position_sec_i64)
    .bind(duration_sec_i64)
    .bind(updated_at)
    .execute(db)
    .await?;
    Ok(())
}

pub async fn get_progress(
    db: &SqlitePool,
    user_id: Uuid,
    tmdb_id: u32,
) -> Result<Vec<ProgressRow>, sqlx::Error> {
    let user_id_str = user_id.to_string();
    let tmdb_id_i64 = tmdb_id as i64;
    sqlx::query_as::<_, ProgressRow>(
        "SELECT user_id, tmdb_id, season, episode, position_sec, duration_sec, updated_at FROM progress WHERE user_id = ? AND tmdb_id = ?",
    )
    .bind(user_id_str)
    .bind(tmdb_id_i64)
    .fetch_all(db)
    .await
}

/// Get all progress for a user (for Continue Watching)
pub async fn get_all_progress(
    db: &SqlitePool,
    user_id: Uuid,
) -> Result<Vec<ProgressRow>, sqlx::Error> {
    let user_id_str = user_id.to_string();
    sqlx::query_as::<_, ProgressRow>(
        "SELECT user_id, tmdb_id, season, episode, position_sec, duration_sec, updated_at FROM progress WHERE user_id = ? ORDER BY updated_at DESC LIMIT 20",
    )
    .bind(user_id_str)
    .fetch_all(db)
    .await
}

/// Get progress for a specific title (movie or series) - for continue watching
pub async fn get_title_progress(
    db: &SqlitePool,
    user_id: Uuid,
    tmdb_id: u32,
) -> Result<Option<ProgressRow>, sqlx::Error> {
    let user_id_str = user_id.to_string();
    let tmdb_id_i64 = tmdb_id as i64;
    sqlx::query_as::<_, ProgressRow>(
        "SELECT user_id, tmdb_id, season, episode, position_sec, duration_sec, updated_at FROM progress WHERE user_id = ? AND tmdb_id = ? ORDER BY updated_at DESC LIMIT 1",
    )
    .bind(user_id_str)
    .bind(tmdb_id_i64)
    .fetch_optional(db)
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

pub async fn add_rating(
    db: &SqlitePool,
    user_id: Uuid,
    tmdb_id: u32,
    score: u8,
) -> Result<(), sqlx::Error> {
    if score < 1 || score > 5 {
        return Err(sqlx::Error::Protocol(
            "Rating must be between 1 and 5".into(),
        ));
    }
    let user_id_str = user_id.to_string();
    let tmdb_id_i64 = tmdb_id as i64;
    let score_i64 = score as i64;
    let rated_at = Utc::now().to_rfc3339();
    sqlx::query(
        "INSERT OR REPLACE INTO ratings (user_id, tmdb_id, score, rated_at) VALUES (?, ?, ?, ?)",
    )
    .bind(user_id_str)
    .bind(tmdb_id_i64)
    .bind(score_i64)
    .bind(rated_at)
    .execute(db)
    .await?;
    Ok(())
}

pub async fn get_rating(
    db: &SqlitePool,
    user_id: Uuid,
    tmdb_id: u32,
) -> Result<Option<RatingRow>, sqlx::Error> {
    let user_id_str = user_id.to_string();
    let tmdb_id_i64 = tmdb_id as i64;
    sqlx::query_as::<_, RatingRow>(
        "SELECT user_id, tmdb_id, score, rated_at FROM ratings WHERE user_id = ? AND tmdb_id = ?",
    )
    .bind(user_id_str)
    .bind(tmdb_id_i64)
    .fetch_optional(db)
    .await
}

/// Get all ratings for a user (for recommendations)
pub async fn get_all_ratings(
    db: &SqlitePool,
    user_id: Uuid,
) -> Result<Vec<RatingRow>, sqlx::Error> {
    let user_id_str = user_id.to_string();
    sqlx::query_as::<_, RatingRow>(
        "SELECT user_id, tmdb_id, score, rated_at FROM ratings WHERE user_id = ? ORDER BY rated_at DESC",
    )
    .bind(user_id_str)
    .fetch_all(db)
    .await
}

/// Get user's ratings with genre info (for genre-based recommendations)
pub async fn get_ratings_with_genres(
    db: &SqlitePool,
    user_id: Uuid,
) -> Result<Vec<RatingWithGenre>, sqlx::Error> {
    let user_id_str = user_id.to_string();
    sqlx::query_as::<_, RatingWithGenre>(
        "SELECT r.tmdb_id, r.score, r.rated_at, t.genres 
         FROM ratings r 
         JOIN titles t ON r.tmdb_id = t.tmdb_id 
         WHERE r.user_id = ?",
    )
    .bind(user_id_str)
    .fetch_all(db)
    .await
}

#[derive(sqlx::FromRow)]
pub struct RatingRow {
    pub user_id: String,
    pub tmdb_id: i64,
    pub score: i64,
    pub rated_at: String,
}

#[derive(sqlx::FromRow)]
pub struct RatingWithGenre {
    pub tmdb_id: i64,
    pub score: i64,
    pub rated_at: String,
    pub genres: String,
}

pub async fn get_source_prefs(
    db: &SqlitePool,
    user_id: Uuid,
    content_type: &str,
) -> Result<Option<SourcePrefRow>, sqlx::Error> {
    let user_id_str = user_id.to_string();
    sqlx::query_as::<_, SourcePrefRow>(
        "SELECT user_id, content_type, ordered_sources FROM source_prefs WHERE user_id = ? AND content_type = ?",
    )
    .bind(user_id_str)
    .bind(content_type)
    .fetch_optional(db)
    .await
}

pub async fn set_source_prefs(
    db: &SqlitePool,
    user_id: Uuid,
    content_type: &str,
    ordered_sources: Vec<String>,
) -> Result<(), sqlx::Error> {
    let user_id_str = user_id.to_string();
    let json = serde_json::to_string(&ordered_sources).unwrap_or_else(|_| "[]".to_string());
    sqlx::query(
        "INSERT OR REPLACE INTO source_prefs (user_id, content_type, ordered_sources) VALUES (?, ?, ?)",
    )
    .bind(user_id_str)
    .bind(content_type)
    .bind(json)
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
    sqlx::query_as::<_, SourceHealthRow>(
        "SELECT provider, success_count, fail_count, avg_latency_ms, last_checked FROM source_health",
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
    sqlx::query(
        "INSERT INTO source_health (provider, success_count, fail_count, avg_latency_ms, last_checked)
         VALUES (?, ?, ?, ?, ?)
         ON CONFLICT(provider) DO UPDATE SET
           success_count = success_count + ?,
           fail_count = fail_count + ?,
           avg_latency_ms = (avg_latency_ms + ?) / 2,
           last_checked = ?",
    )
    .bind(provider)
    .bind(success_i64)
    .bind(fail_i64)
    .bind(latency_ms_i64)
    .bind(now.clone())
    .bind(success_i64)
    .bind(fail_i64)
    .bind(latency_ms_i64)
    .bind(now.clone())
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

/// Trakt integration functions
pub async fn update_user_trakt_tokens(
    db: &SqlitePool,
    user_id: Uuid,
    token_response: &TraktTokenResponse,
) -> Result<(), sqlx::Error> {
    let user_id_str = user_id.to_string();
    let expires_at = Utc::now() + chrono::Duration::seconds(token_response.expires_in as i64);
    sqlx::query(
        "UPDATE users SET trakt_token = ?, trakt_refresh_token = ?, trakt_expires_at = ? WHERE id = ?",
    )
    .bind(&token_response.access_token)
    .bind(&token_response.refresh_token)
    .bind(expires_at.to_rfc3339())
    .bind(user_id_str)
    .execute(db)
    .await?;
    Ok(())
}

pub async fn get_user_trakt_token(
    db: &SqlitePool,
    user_id: Uuid,
) -> Result<Option<String>, sqlx::Error> {
    let user_id_str = user_id.to_string();
    let row = sqlx::query_as::<_, (Option<String>,)>("SELECT trakt_token FROM users WHERE id = ?")
        .bind(user_id_str)
        .fetch_optional(db)
        .await?;
    Ok(row.map(|r| r.0).flatten())
}

pub async fn get_user_trakt_refresh_token(
    db: &SqlitePool,
    user_id: Uuid,
) -> Result<Option<String>, sqlx::Error> {
    let user_id_str = user_id.to_string();
    let row = sqlx::query_as::<_, (Option<String>,)>(
        "SELECT trakt_refresh_token FROM users WHERE id = ?",
    )
    .bind(user_id_str)
    .fetch_optional(db)
    .await?;
    Ok(row.map(|r| r.0).flatten())
}

pub async fn get_user_trakt_expires_at(
    db: &SqlitePool,
    user_id: Uuid,
) -> Result<Option<DateTime<Utc>>, sqlx::Error> {
    let user_id_str = user_id.to_string();
    let row =
        sqlx::query_as::<_, (Option<String>,)>("SELECT trakt_expires_at FROM users WHERE id = ?")
            .bind(user_id_str)
            .fetch_optional(db)
            .await?;
    Ok(row.and_then(|r| r.0).and_then(|s| {
        DateTime::parse_from_rfc3339(&s)
            .ok()
            .map(|dt| dt.with_timezone(&Utc))
    }))
}

/// Mood preferences
pub async fn set_user_mood(db: &SqlitePool, user_id: Uuid, mood: Mood) -> Result<(), sqlx::Error> {
    let user_id_str = user_id.to_string();
    let mood_str = mood.to_string();
    sqlx::query("INSERT OR REPLACE INTO user_moods (user_id, mood, updated_at) VALUES (?, ?, ?)")
        .bind(user_id_str)
        .bind(mood_str)
        .bind(Utc::now().to_rfc3339())
        .execute(db)
        .await?;
    Ok(())
}

pub async fn get_user_mood(db: &SqlitePool, user_id: Uuid) -> Result<Option<Mood>, sqlx::Error> {
    let user_id_str = user_id.to_string();
    let row = sqlx::query_as::<_, (String,)>("SELECT mood FROM user_moods WHERE user_id = ?")
        .bind(user_id_str)
        .fetch_optional(db)
        .await?;
    Ok(row.map(|r| r.0.parse().ok()).flatten())
}

/// Recommendation functions
/// Get genre-based recommendations: titles in genres user rated highly
pub async fn get_genre_based_recommendations(
    db: &SqlitePool,
    user_id: Uuid,
    limit: u32,
) -> Result<Vec<RecommendationRow>, sqlx::Error> {
    let user_id_str = user_id.to_string();
    sqlx::query_as::<_, RecommendationRow>(
        "WITH user_genres AS (
            SELECT json_each.value as genre, AVG(r.score) as avg_rating
            FROM ratings r
            JOIN titles t ON r.tmdb_id = t.tmdb_id
            JOIN json_each(t.genres)
            WHERE r.user_id = ? AND r.score >= 4
            GROUP BY json_each.value
            HAVING avg_rating >= 4
        ),
        candidate_titles AS (
            SELECT tmdb_id, kind, title, overview, poster_path, backdrop_path, release_year, rating, runtime, genres
            FROM titles
            WHERE tmdb_id NOT IN (SELECT tmdb_id FROM ratings WHERE user_id = ?)
              AND tmdb_id NOT IN (SELECT tmdb_id FROM watchlist WHERE user_id = ?)
        )
        SELECT ct.tmdb_id, ct.kind, ct.title, ct.poster_path, 
               ug.genre as reason_genre, ug.avg_rating
        FROM candidate_titles ct
        JOIN json_each(ct.genres) j
        JOIN user_genres ug ON j.value = ug.genre
        ORDER BY ug.avg_rating DESC, ct.rating DESC
        LIMIT ?",
    )
    .bind(user_id_str.clone())
    .bind(user_id_str.clone())
    .bind(user_id_str)
    .bind(limit as i64)
    .fetch_all(db)
    .await
}

/// Get mood-based recommendations
pub async fn get_mood_based_recommendations(
    db: &SqlitePool,
    user_id: Uuid,
    mood: Mood,
    limit: u32,
) -> Result<Vec<RecommendationRow>, sqlx::Error> {
    let user_id_str = user_id.to_string();
    let mood_str = mood.to_string();
    // Map moods to TMDB genre IDs
    let genre_ids = match mood {
        Mood::Chill => "99,10751,10762",     // Documentary, Family, Kids
        Mood::Hype => "28,12,878",           // Action, Adventure, Sci-Fi
        Mood::Scary => "27,9648,53",         // Horror, Mystery, Thriller
        Mood::FeelGood => "35,10751,10749",  // Comedy, Family, Romance
        Mood::Thoughtful => "18,36,99",      // Drama, History, Documentary
        Mood::Nostalgic => "10770,36,10752", // TV Movie, History, War
    };
    sqlx::query_as::<_, RecommendationRow>(
        "SELECT tmdb_id, kind, title, overview, poster_path, backdrop_path, release_year, rating, runtime, genres
         FROM titles
         WHERE tmdb_id NOT IN (SELECT tmdb_id FROM ratings WHERE user_id = ?)
           AND tmdb_id NOT IN (SELECT tmdb_id FROM watchlist WHERE user_id = ?)
           AND genres LIKE '%' || ? || '%'
         ORDER BY rating DESC
         LIMIT ?",
    )
    .bind(user_id_str.clone())
    .bind(user_id_str)
    .bind(genre_ids)
    .bind(limit as i64)
    .fetch_all(db)
    .await
}

/// Get general recommendations based on user's rating patterns
pub async fn get_general_recommendations(
    db: &SqlitePool,
    user_id: Uuid,
    limit: u32,
) -> Result<Vec<RecommendationRow>, sqlx::Error> {
    let user_id_str = user_id.to_string();
    sqlx::query_as::<_, RecommendationRow>(
        "WITH user_profile AS (
            SELECT json_each.value as genre, AVG(r.score) as avg_rating
            FROM ratings r
            JOIN titles t ON r.tmdb_id = t.tmdb_id
            JOIN json_each(t.genres)
            WHERE r.user_id = ?
            GROUP BY json_each.value
        ),
        scored_titles AS (
            SELECT ct.tmdb_id, ct.kind, ct.title, ct.overview, ct.poster_path, ct.backdrop_path, 
                   ct.release_year, ct.rating, ct.runtime, ct.genres,
                   SUM(COALESCE(up.avg_rating, 0)) as genre_score
            FROM titles ct
            LEFT JOIN json_each(ct.genres) j
            LEFT JOIN user_profile up ON j.value = up.genre
            WHERE ct.tmdb_id NOT IN (SELECT tmdb_id FROM ratings WHERE user_id = ?)
              AND ct.tmdb_id NOT IN (SELECT tmdb_id FROM watchlist WHERE user_id = ?)
            GROUP BY ct.tmdb_id
        )
        SELECT tmdb_id, kind, title, overview, poster_path, backdrop_path, release_year, rating, runtime, genres
        FROM scored_titles
        ORDER BY genre_score DESC, rating DESC
        LIMIT ?",
    )
    .bind(user_id_str.clone())
    .bind(user_id_str.clone())
    .bind(user_id_str)
    .bind(limit as i64)
    .fetch_all(db)
    .await
}

/// Get continue watching recommendations
pub async fn get_continue_watching(
    db: &SqlitePool,
    user_id: Uuid,
    limit: u32,
) -> Result<Vec<RecommendationRow>, sqlx::Error> {
    let user_id_str = user_id.to_string();
    sqlx::query_as::<_, RecommendationRow>(
        "SELECT t.tmdb_id, t.kind, t.title, t.overview, t.poster_path, t.backdrop_path, 
                t.release_year, t.rating, t.runtime, t.genres,
                p.position_sec, p.duration_sec, p.season, p.episode
         FROM progress p
         JOIN titles t ON p.tmdb_id = t.tmdb_id
         WHERE p.user_id = ?
           AND p.position_sec > 0
           AND (p.duration_sec IS NULL OR p.position_sec < p.duration_sec * 0.95)
         ORDER BY p.updated_at DESC
         LIMIT ?",
    )
    .bind(user_id_str)
    .bind(limit as i64)
    .fetch_all(db)
    .await
}

#[derive(sqlx::FromRow)]
pub struct RecommendationRow {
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
    pub reason_genre: Option<String>,
    pub avg_rating: Option<f64>,
    pub position_sec: Option<i64>,
    pub duration_sec: Option<i64>,
    pub season: Option<i64>,
    pub episode: Option<i64>,
}

impl From<RecommendationRow> for Title {
    fn from(r: RecommendationRow) -> Self {
        let kind = match r.kind.as_str() {
            "movie" => TitleKind::Movie,
            "series" => TitleKind::Series,
            _ => TitleKind::Movie,
        };
        let genres = r
            .genres
            .split(',')
            .filter(|s| !s.is_empty())
            .map(|s| s.to_string())
            .collect();
        Title {
            tmdb_id: r.tmdb_id as u32,
            kind,
            title: r.title,
            overview: r.overview,
            poster_path: r.poster_path,
            backdrop_path: r.backdrop_path,
            release_year: r.release_year.map(|y| y as u16),
            rating: r.rating.map(|r| r as f32),
            vote_count: None,
            runtime: r.runtime.map(|r| r as u32),
            genres,
            imdb_id: None,
        }
    }
}

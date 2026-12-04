use axum::{
    extract::{Path, Query, State},
    http::StatusCode,
    Json,
};
use byany_common::{Title, TitleKind, WatchlistStatus};
use byany_core::ResolveResult;
use serde::{Deserialize, Serialize};
use std::sync::Arc;
use crate::{AppState};
use crate::auth::Session;

#[derive(Deserialize)]
pub struct SearchParams {
    pub q: String,
}

#[derive(Serialize)]
pub struct SearchResult {
    pub tmdb_id: u32,
    pub kind: String,
    pub title: String,
    pub poster_path: Option<String>,
    pub release_year: Option<u16>,
    pub rating: Option<f32>,
}

#[derive(Serialize)]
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

#[derive(Deserialize)]
pub struct SourcesParams {
    pub season: Option<u32>,
    pub episode: Option<u32>,
}

#[derive(Serialize)]
pub struct SourcesResponse {
    pub url: String,
    pub provider: String,
    pub quality: Option<String>,
    pub lang: Option<String>,
}

#[derive(Deserialize)]
pub struct WatchlistRequest {
    pub tmdb_id: u32,
    pub status: Option<String>,
}

#[derive(Serialize)]
pub struct WatchlistEntryResponse {
    pub tmdb_id: u32,
    pub status: String,
    pub added_at: String,
}

#[derive(Deserialize)]
pub struct ProgressRequest {
    pub tmdb_id: u32,
    pub season: Option<u32>,
    pub episode: Option<u32>,
    pub position_sec: u64,
    pub duration_sec: Option<u64>,
}

#[derive(Serialize)]
pub struct ProgressResponse {
    pub tmdb_id: u32,
    pub season: Option<u32>,
    pub episode: Option<u32>,
    pub position_sec: u64,
    pub duration_sec: Option<u64>,
    pub updated_at: String,
}

#[derive(Deserialize)]
pub struct RatingRequest {
    pub tmdb_id: u32,
    pub score: u8,
}

#[derive(Serialize)]
pub struct RatingResponse {
    pub tmdb_id: u32,
    pub score: u8,
    pub rated_at: String,
}

#[derive(Deserialize)]
pub struct ListParams {
    pub genre: Option<String>,
    pub sort: Option<String>,
    pub page: Option<u32>,
}

#[derive(Serialize)]
pub struct TrendingResponse {
    pub movies: Vec<SearchResult>,
    pub tv: Vec<SearchResult>,
}

#[derive(Serialize)]
pub struct Genre {
    pub id: u32,
    pub name: String,
}

#[derive(Serialize)]
pub struct ListResponse {
    pub results: Vec<SearchResult>,
    pub page: u32,
    pub total_pages: u32,
}

pub async fn trending(
    State(state): State<Arc<AppState>>,
) -> Json<TrendingResponse> {
    let limit: i64 = 20;
    let movies_rows = sqlx::query_as::<_, crate::db::TitleRow>(
        "SELECT tmdb_id, kind, title, overview, poster_path, backdrop_path, release_year, rating, runtime, genres FROM titles WHERE kind = 'movie' ORDER BY rating DESC LIMIT ?",
    )
    .bind(limit)
    .fetch_all(&state.db)
    .await
    .unwrap_or_default();

    let tv_rows = sqlx::query_as::<_, crate::db::TitleRow>(
        "SELECT tmdb_id, kind, title, overview, poster_path, backdrop_path, release_year, rating, runtime, genres FROM titles WHERE kind = 'series' ORDER BY rating DESC LIMIT ?",
    )
    .bind(limit)
    .fetch_all(&state.db)
    .await
    .unwrap_or_default();

    let movies: Vec<SearchResult> = movies_rows
        .into_iter()
        .map(|r| {
            let title: Title = r.into();
            SearchResult {
                tmdb_id: title.tmdb_id,
                kind: format!("{:?}", title.kind).to_lowercase(),
                title: title.title,
                poster_path: title.poster_path,
                release_year: title.release_year,
                rating: title.rating,
            }
        })
        .collect();

    let tv: Vec<SearchResult> = tv_rows
        .into_iter()
        .map(|r| {
            let title: Title = r.into();
            SearchResult {
                tmdb_id: title.tmdb_id,
                kind: format!("{:?}", title.kind).to_lowercase(),
                title: title.title,
                poster_path: title.poster_path,
                release_year: title.release_year,
                rating: title.rating,
            }
        })
        .collect();

    Json(TrendingResponse { movies, tv })
}

pub async fn genres() -> Json<Vec<Genre>> {
    Json(vec![
        Genre { id: 28, name: "Action".into() },
        Genre { id: 12, name: "Adventure".into() },
        Genre { id: 16, name: "Animation".into() },
        Genre { id: 35, name: "Comedy".into() },
        Genre { id: 80, name: "Crime".into() },
        Genre { id: 99, name: "Documentary".into() },
        Genre { id: 18, name: "Drama".into() },
        Genre { id: 10751, name: "Family".into() },
        Genre { id: 14, name: "Fantasy".into() },
        Genre { id: 36, name: "History".into() },
        Genre { id: 27, name: "Horror".into() },
        Genre { id: 10402, name: "Music".into() },
        Genre { id: 9648, name: "Mystery".into() },
        Genre { id: 10749, name: "Romance".into() },
        Genre { id: 878, name: "Science Fiction".into() },
        Genre { id: 10770, name: "TV Movie".into() },
        Genre { id: 53, name: "Thriller".into() },
        Genre { id: 10752, name: "War".into() },
        Genre { id: 37, name: "Western".into() },
        Genre { id: 10762, name: "Kids".into() },
        Genre { id: 10763, name: "News".into() },
        Genre { id: 10764, name: "Reality".into() },
        Genre { id: 10765, name: "Sci-Fi & Fantasy".into() },
        Genre { id: 10766, name: "Soap".into() },
        Genre { id: 10767, name: "Talk".into() },
        Genre { id: 10768, name: "War & Politics".into() },
    ])
}

pub async fn movies_list(
    State(state): State<Arc<AppState>>,
    Query(params): Query<ListParams>,
) -> Result<Json<ListResponse>, (StatusCode, String)> {
    let page = params.page.unwrap_or(1).max(1);
    let limit: i64 = 20;
    let offset = ((page - 1) as i64) * limit;

    let genre_filter = params.genre.as_deref().unwrap_or("");
    let sort = params.sort.as_deref().unwrap_or("popular");

    let order_clause = match sort {
        "top_rated" => "rating DESC".to_string(),
        "newest" => "release_year DESC".to_string(),
        "oldest" => "release_year ASC".to_string(),
        "highest_grossing" => "rating DESC".to_string(),
        _ => "rating DESC".to_string(),
    };

    let query = format!(
        "SELECT tmdb_id, kind, title, overview, poster_path, backdrop_path, release_year, rating, runtime, genres FROM titles WHERE kind = 'movie' {} ORDER BY {} LIMIT ? OFFSET ?",
        if genre_filter.is_empty() { "".to_string() } else { format!("AND genres LIKE '%{}%'", genre_filter) },
        order_clause
    );

    let rows = sqlx::query_as::<_, crate::db::TitleRow>(&query)
        .bind(limit)
        .bind(offset)
        .fetch_all(&state.db)
        .await
        .map_err(|e| (StatusCode::INTERNAL_SERVER_ERROR, e.to_string()))?;

    let results: Vec<SearchResult> = rows
        .into_iter()
        .map(|r| {
            let title: Title = r.into();
            SearchResult {
                tmdb_id: title.tmdb_id,
                kind: format!("{:?}", title.kind).to_lowercase(),
                title: title.title,
                poster_path: title.poster_path,
                release_year: title.release_year,
                rating: title.rating,
            }
        })
        .collect();

    Ok(Json(ListResponse {
        results,
        page,
        total_pages: 1,
    }))
}

pub async fn tv_list(
    State(state): State<Arc<AppState>>,
    Query(params): Query<ListParams>,
) -> Result<Json<ListResponse>, (StatusCode, String)> {
    let page = params.page.unwrap_or(1).max(1);
    let limit: i64 = 20;
    let offset = ((page - 1) as i64) * limit;

    let genre_filter = params.genre.as_deref().unwrap_or("");
    let sort = params.sort.as_deref().unwrap_or("popular");

    let order_clause = match sort {
        "top_rated" => "rating DESC".to_string(),
        "newest" => "release_year DESC".to_string(),
        "oldest" => "release_year ASC".to_string(),
        _ => "rating DESC".to_string(),
    };

    let query = format!(
        "SELECT tmdb_id, kind, title, overview, poster_path, backdrop_path, release_year, rating, runtime, genres FROM titles WHERE kind = 'series' {} ORDER BY {} LIMIT ? OFFSET ?",
        if genre_filter.is_empty() { "".to_string() } else { format!("AND genres LIKE '%{}%'", genre_filter) },
        order_clause
    );

    let rows = sqlx::query_as::<_, crate::db::TitleRow>(&query)
        .bind(limit)
        .bind(offset)
        .fetch_all(&state.db)
        .await
        .map_err(|e| (StatusCode::INTERNAL_SERVER_ERROR, e.to_string()))?;

    let results: Vec<SearchResult> = rows
        .into_iter()
        .map(|r| {
            let title: Title = r.into();
            SearchResult {
                tmdb_id: title.tmdb_id,
                kind: format!("{:?}", title.kind).to_lowercase(),
                title: title.title,
                poster_path: title.poster_path,
                release_year: title.release_year,
                rating: title.rating,
            }
        })
        .collect();

    Ok(Json(ListResponse {
        results,
        page,
        total_pages: 1,
    }))
}

pub async fn search(
    State(state): State<Arc<AppState>>,
    Query(params): Query<SearchParams>,
) -> Json<Vec<SearchResult>> {
    let results = crate::db::search_titles(&state.db, &params.q).await.unwrap_or_default();
    Json(
        results
            .into_iter()
            .map(|r| {
                let title: Title = r.into();
                SearchResult {
                    tmdb_id: title.tmdb_id,
                    kind: format!("{:?}", title.kind).to_lowercase(),
                    title: title.title,
                    poster_path: title.poster_path,
                    release_year: title.release_year,
                    rating: title.rating,
                }
            })
            .collect(),
    )
}

pub async fn title_detail(
    State(state): State<Arc<AppState>>,
    Path(id): Path<u32>,
) -> Result<Json<TitleDetail>, (StatusCode, String)> {
    let row = crate::db::get_title_by_id(&state.db, id)
        .await
        .map_err(|e| (StatusCode::INTERNAL_SERVER_ERROR, e.to_string()))?
        .ok_or((StatusCode::NOT_FOUND, "Title not found".into()))?;

    let title: Title = row.into();
    Ok(Json(TitleDetail {
        tmdb_id: title.tmdb_id,
        kind: format!("{:?}", title.kind).to_lowercase(),
        title: title.title,
        overview: title.overview,
        poster_path: title.poster_path,
        backdrop_path: title.backdrop_path,
        release_year: title.release_year,
        rating: title.rating,
        runtime: title.runtime,
        genres: title.genres,
    }))
}

pub async fn get_sources(
    State(state): State<Arc<AppState>>,
    Path(id): Path<u32>,
    Query(params): Query<SourcesParams>,
) -> Result<Json<SourcesResponse>, (StatusCode, String)> {
    let title_row = crate::db::get_title_by_id(&state.db, id)
        .await
        .map_err(|e| (StatusCode::INTERNAL_SERVER_ERROR, e.to_string()))?
        .ok_or((StatusCode::NOT_FOUND, "Title not found".into()))?;

    let title: Title = title_row.into();

    let user_order = vec!["vidsrc.sh".to_string(), "screenscape.me".to_string(), "vsembed.su".to_string()];

    let mut resolver = state.resolver.write().await;
    let result = resolver
        .resolve(&title, params.season, params.episode, &user_order)
        .await;

    match result {
        ResolveResult::Found(candidate) => {
            crate::db::update_source_health(&state.db, &candidate.provider, true, candidate.latency_ms.unwrap_or(0))
                .await
                .ok();
            Ok(Json(SourcesResponse {
                url: candidate.url,
                provider: candidate.provider,
                quality: candidate.quality,
                lang: candidate.lang,
            }))
        }
        ResolveResult::ProviderFailed(err) => Err((StatusCode::SERVICE_UNAVAILABLE, err)),
        ResolveResult::AllProvidersFailed => Err((StatusCode::SERVICE_UNAVAILABLE, "All providers failed".into())),
    }
}

pub async fn get_watchlist(
    State(state): State<Arc<AppState>>,
    axum::Extension(session): axum::Extension<Session>,
) -> Json<Vec<WatchlistEntryResponse>> {
    let entries = crate::db::get_watchlist(&state.db, session.user_id).await.unwrap_or_default();
    Json(
        entries
            .into_iter()
            .map(|e| WatchlistEntryResponse {
                tmdb_id: e.tmdb_id as u32,
                status: e.status,
                added_at: e.added_at,
            })
            .collect(),
    )
}

pub async fn add_to_watchlist(
    State(state): State<Arc<AppState>>,
    axum::Extension(session): axum::Extension<Session>,
    Json(payload): Json<WatchlistRequest>,
) -> Result<Json<WatchlistEntryResponse>, (StatusCode, String)> {
    let status = payload
        .status
        .as_deref()
        .and_then(|s| match s {
            "plan_to_watch" => Some(WatchlistStatus::PlanToWatch),
            "watching" => Some(WatchlistStatus::Watching),
            "completed" => Some(WatchlistStatus::Completed),
            "dropped" => Some(WatchlistStatus::Dropped),
            _ => None,
        })
        .unwrap_or(WatchlistStatus::PlanToWatch);

    crate::db::add_to_watchlist(&state.db, session.user_id, payload.tmdb_id, status)
        .await
        .map_err(|e| (StatusCode::INTERNAL_SERVER_ERROR, e.to_string()))?;

    Ok(Json(WatchlistEntryResponse {
        tmdb_id: payload.tmdb_id,
        status: status.to_db_string().to_string(),
        added_at: chrono::Utc::now().to_rfc3339(),
    }))
}

pub async fn update_progress(
    State(state): State<Arc<AppState>>,
    axum::Extension(session): axum::Extension<Session>,
    Json(payload): Json<ProgressRequest>,
) -> Result<Json<ProgressResponse>, (StatusCode, String)> {
    crate::db::update_progress(
        &state.db,
        session.user_id,
        payload.tmdb_id,
        payload.season,
        payload.episode,
        payload.position_sec,
        payload.duration_sec,
    )
    .await
    .map_err(|e| (StatusCode::INTERNAL_SERVER_ERROR, e.to_string()))?;

    Ok(Json(ProgressResponse {
        tmdb_id: payload.tmdb_id,
        season: payload.season,
        episode: payload.episode,
        position_sec: payload.position_sec,
        duration_sec: payload.duration_sec,
        updated_at: chrono::Utc::now().to_rfc3339(),
    }))
}

pub async fn get_progress(
    State(state): State<Arc<AppState>>,
    axum::Extension(session): axum::Extension<Session>,
    Path(id): Path<u32>,
) -> Json<Vec<ProgressResponse>> {
    let entries = crate::db::get_progress(&state.db, session.user_id, id).await.unwrap_or_default();
    Json(
        entries
            .into_iter()
            .map(|e| ProgressResponse {
                tmdb_id: e.tmdb_id as u32,
                season: e.season.map(|s| s as u32),
                episode: e.episode.map(|e| e as u32),
                position_sec: e.position_sec as u64,
                duration_sec: e.duration_sec.map(|d| d as u64),
                updated_at: e.updated_at,
            })
            .collect(),
    )
}

pub async fn add_rating(
    State(state): State<Arc<AppState>>,
    axum::Extension(session): axum::Extension<Session>,
    Json(payload): Json<RatingRequest>,
) -> Result<Json<RatingResponse>, (StatusCode, String)> {
    if payload.score < 1 || payload.score > 10 {
        return Err((StatusCode::BAD_REQUEST, "Score must be between 1 and 10".into()));
    }

    crate::db::add_rating(&state.db, session.user_id, payload.tmdb_id, payload.score)
        .await
        .map_err(|e| (StatusCode::INTERNAL_SERVER_ERROR, e.to_string()))?;

    Ok(Json(RatingResponse {
        tmdb_id: payload.tmdb_id,
        score: payload.score,
        rated_at: chrono::Utc::now().to_rfc3339(),
    }))
}
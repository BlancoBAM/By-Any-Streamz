use crate::AppState;
use crate::auth::Session;
use axum::{
    Json,
    extract::{Path, Query, State},
    http::StatusCode,
};
use bas_common::{Mood, Title, TitleKind, WatchlistStatus};
use bas_core::ResolveResult;
use serde::{Deserialize, Serialize};
use std::sync::Arc;
use uuid::Uuid;

#[derive(Deserialize)]
pub struct SearchParams {
    pub q: String,
    pub page: Option<u32>,
}

#[derive(Serialize)]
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
    pub imdb_id: Option<String>,
    pub seasons: Option<Vec<SeasonInfo>>,
}

#[derive(Serialize)]
pub struct SeasonInfo {
    pub season_number: u32,
    pub name: Option<String>,
    pub overview: Option<String>,
    pub poster_path: Option<String>,
    pub air_date: Option<String>,
    pub episode_count: u32,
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
    pub score: u8, // 1-5 stars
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
    pub total_results: u32,
}

#[derive(Serialize)]
pub struct SourceHealth {
    pub name: String,
    pub success_count: u64,
    pub fail_count: u64,
    pub avg_latency_ms: u64,
    pub last_checked: Option<String>,
}

#[derive(Deserialize)]
pub struct ReorderSourcesRequest {
    pub content_type: String,
    pub ordered_sources: Vec<String>,
}

#[derive(Deserialize)]
pub struct MoodRequest {
    pub mood: String,
}

#[derive(Serialize)]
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
    pub reason_type: String, // "mood" | "genre" | "similar" | "continue" | "trending"
    pub progress: Option<ContinueProgress>,
}

#[derive(Serialize)]
pub struct ContinueProgress {
    pub position_sec: u64,
    pub duration_sec: Option<u64>,
    pub season: Option<u32>,
    pub episode: Option<u32>,
    pub progress_percent: f32,
}

#[derive(Deserialize)]
pub struct TraktAuthRequest {
    pub code: String,
}

#[derive(Serialize)]
pub struct TraktAuthResponse {
    pub success: bool,
    pub message: String,
}

#[derive(Deserialize)]
pub struct TraktSyncRequest {
    pub sync_watchlist: bool,
    pub sync_ratings: bool,
    pub sync_progress: bool,
}

#[derive(Serialize)]
pub struct TraktSyncResponse {
    pub success: bool,
    pub watchlist_synced: u32,
    pub ratings_synced: u32,
    pub progress_synced: u32,
    pub errors: Vec<String>,
}

pub async fn trending(
    State(state): State<Arc<AppState>>,
) -> Result<Json<TrendingResponse>, (StatusCode, String)> {
    let movies_resp = state
        .tmdb
        .trending("movie", "week", 1)
        .await
        .map_err(|e| (StatusCode::INTERNAL_SERVER_ERROR, e))?;
    let tv_resp = state
        .tmdb
        .trending("tv", "week", 1)
        .await
        .map_err(|e| (StatusCode::INTERNAL_SERVER_ERROR, e))?;

    let movies: Vec<SearchResult> = movies_resp
        .results
        .into_iter()
        .filter(|r| r.media_type.as_deref() == Some("movie"))
        .map(|r| SearchResult {
            tmdb_id: r.id,
            kind: "movie".into(),
            title: r.title.unwrap_or_default(),
            overview: r.overview,
            poster_path: r.poster_path,
            backdrop_path: r.backdrop_path,
            release_year: r
                .release_date
                .as_ref()
                .and_then(|d| d.split('-').next().and_then(|y| y.parse().ok())),
            rating: r.vote_average,
        })
        .collect();

    let tv: Vec<SearchResult> = tv_resp
        .results
        .into_iter()
        .filter(|r| r.media_type.as_deref() == Some("tv"))
        .map(|r| SearchResult {
            tmdb_id: r.id,
            kind: "series".into(),
            title: r.name.unwrap_or_default(),
            overview: r.overview,
            poster_path: r.poster_path,
            backdrop_path: r.backdrop_path,
            release_year: r
                .first_air_date
                .as_ref()
                .and_then(|d| d.split('-').next().and_then(|y| y.parse().ok())),
            rating: r.vote_average,
        })
        .collect();

    Ok(Json(TrendingResponse { movies, tv }))
}

pub async fn genres() -> Result<Json<Vec<Genre>>, (StatusCode, String)> {
    Ok(Json(vec![
        Genre {
            id: 28,
            name: "Action".into(),
        },
        Genre {
            id: 12,
            name: "Adventure".into(),
        },
        Genre {
            id: 16,
            name: "Animation".into(),
        },
        Genre {
            id: 35,
            name: "Comedy".into(),
        },
        Genre {
            id: 80,
            name: "Crime".into(),
        },
        Genre {
            id: 99,
            name: "Documentary".into(),
        },
        Genre {
            id: 18,
            name: "Drama".into(),
        },
        Genre {
            id: 10751,
            name: "Family".into(),
        },
        Genre {
            id: 14,
            name: "Fantasy".into(),
        },
        Genre {
            id: 36,
            name: "History".into(),
        },
        Genre {
            id: 27,
            name: "Horror".into(),
        },
        Genre {
            id: 10402,
            name: "Music".into(),
        },
        Genre {
            id: 9648,
            name: "Mystery".into(),
        },
        Genre {
            id: 10749,
            name: "Romance".into(),
        },
        Genre {
            id: 878,
            name: "Science Fiction".into(),
        },
        Genre {
            id: 10770,
            name: "TV Movie".into(),
        },
        Genre {
            id: 53,
            name: "Thriller".into(),
        },
        Genre {
            id: 10752,
            name: "War".into(),
        },
        Genre {
            id: 37,
            name: "Western".into(),
        },
        Genre {
            id: 10762,
            name: "Kids".into(),
        },
        Genre {
            id: 10763,
            name: "News".into(),
        },
        Genre {
            id: 10764,
            name: "Reality".into(),
        },
        Genre {
            id: 10765,
            name: "Sci-Fi & Fantasy".into(),
        },
        Genre {
            id: 10766,
            name: "Soap".into(),
        },
        Genre {
            id: 10767,
            name: "Talk".into(),
        },
        Genre {
            id: 10768,
            name: "War & Politics".into(),
        },
    ]))
}

pub async fn movies_list(
    State(state): State<Arc<AppState>>,
    Query(params): Query<ListParams>,
) -> Result<Json<ListResponse>, (StatusCode, String)> {
    let page = params.page.unwrap_or(1).max(1);
    let genre_filter = params.genre.as_deref().unwrap_or("");
    let sort = params.sort.as_deref().unwrap_or("popularity.desc");

    let sort_param = match sort {
        "top_rated" => "vote_average.desc",
        "newest" => "primary_release_date.desc",
        "oldest" => "primary_release_date.asc",
        "popular" => "popularity.desc",
        _ => "popularity.desc",
    };

    let mut tmdb_params = vec![
        ("page", page.to_string()),
        ("sort_by", sort_param.to_string()),
        ("include_adult", "false".to_string()),
        ("language", "en-US".to_string()),
    ];

    if !genre_filter.is_empty() {
        tmdb_params.push(("with_genres", genre_filter.to_string()));
    }

    let resp = state
        .tmdb
        .discover_movies(
            &tmdb_params
                .iter()
                .map(|(k, v)| (*k, v.as_str()))
                .collect::<Vec<_>>(),
        )
        .await
        .map_err(|e| (StatusCode::INTERNAL_SERVER_ERROR, e))?;

    let results: Vec<SearchResult> = resp
        .results
        .into_iter()
        .filter(|r| r.media_type.as_deref() == Some("movie") || r.media_type.is_none())
        .map(|r| SearchResult {
            tmdb_id: r.id,
            kind: "movie".into(),
            title: r.title.unwrap_or_default(),
            overview: r.overview,
            poster_path: r.poster_path,
            backdrop_path: r.backdrop_path,
            release_year: r
                .release_date
                .as_ref()
                .and_then(|d| d.split('-').next().and_then(|y| y.parse().ok())),
            rating: r.vote_average,
        })
        .collect();

    Ok(Json(ListResponse {
        results,
        page: resp.page,
        total_pages: resp.total_pages,
        total_results: resp.total_results,
    }))
}

pub async fn tv_list(
    State(state): State<Arc<AppState>>,
    Query(params): Query<ListParams>,
) -> Result<Json<ListResponse>, (StatusCode, String)> {
    let page = params.page.unwrap_or(1).max(1);
    let genre_filter = params.genre.as_deref().unwrap_or("");
    let sort = params.sort.as_deref().unwrap_or("popularity.desc");

    let sort_param = match sort {
        "top_rated" => "vote_average.desc",
        "newest" => "first_air_date.desc",
        "oldest" => "first_air_date.asc",
        "popular" => "popularity.desc",
        _ => "popularity.desc",
    };

    let mut tmdb_params = vec![
        ("page", page.to_string()),
        ("sort_by", sort_param.to_string()),
        ("include_adult", "false".to_string()),
        ("language", "en-US".to_string()),
    ];

    if !genre_filter.is_empty() {
        tmdb_params.push(("with_genres", genre_filter.to_string()));
    }

    let resp = state
        .tmdb
        .discover_tv(
            &tmdb_params
                .iter()
                .map(|(k, v)| (*k, v.as_str()))
                .collect::<Vec<_>>(),
        )
        .await
        .map_err(|e| (StatusCode::INTERNAL_SERVER_ERROR, e))?;

    let results: Vec<SearchResult> = resp
        .results
        .into_iter()
        .filter(|r| r.media_type.as_deref() == Some("tv"))
        .map(|r| SearchResult {
            tmdb_id: r.id,
            kind: "series".into(),
            title: r.name.unwrap_or_default(),
            overview: r.overview,
            poster_path: r.poster_path,
            backdrop_path: r.backdrop_path,
            release_year: r
                .first_air_date
                .as_ref()
                .and_then(|d| d.split('-').next().and_then(|y| y.parse().ok())),
            rating: r.vote_average,
        })
        .collect();

    Ok(Json(ListResponse {
        results,
        page: resp.page,
        total_pages: resp.total_pages,
        total_results: resp.total_results,
    }))
}

pub async fn search(
    State(state): State<Arc<AppState>>,
    Query(params): Query<SearchParams>,
) -> Result<Json<Vec<SearchResult>>, (StatusCode, String)> {
    let page = params.page.unwrap_or(1).max(1);
    let resp = state
        .tmdb
        .search_multi(&params.q, page)
        .await
        .map_err(|e| (StatusCode::INTERNAL_SERVER_ERROR, e))?;

    let results: Vec<SearchResult> = resp
        .results
        .into_iter()
        .filter(|r| matches!(r.media_type.as_deref(), Some("movie") | Some("tv")))
        .map(|r| SearchResult {
            tmdb_id: r.id,
            kind: match r.media_type.as_deref() {
                Some("tv") => "series".into(),
                _ => "movie".into(),
            },
            title: r.title.or(r.name).unwrap_or_default(),
            overview: r.overview,
            poster_path: r.poster_path,
            backdrop_path: r.backdrop_path,
            release_year: r
                .release_date
                .or(r.first_air_date)
                .and_then(|d| d.split('-').next().and_then(|y| y.parse().ok())),
            rating: r.vote_average,
        })
        .collect();

    Ok(Json(results))
}

pub async fn title_detail(
    State(state): State<Arc<AppState>>,
    Path(id): Path<u32>,
) -> Result<Json<TitleDetail>, (StatusCode, String)> {
    let movie_result = state.tmdb.movie_details(id).await;
    if let Ok(movie) = movie_result {
        return Ok(Json(TitleDetail {
            tmdb_id: movie.id,
            kind: "movie".into(),
            title: movie.title,
            overview: movie.overview,
            poster_path: movie.poster_path,
            backdrop_path: movie.backdrop_path,
            release_year: movie
                .release_date
                .as_ref()
                .and_then(|d| d.split('-').next().and_then(|y| y.parse().ok())),
            rating: movie.vote_average,
            runtime: movie.runtime,
            genres: movie.genres.iter().map(|g| g.name.clone()).collect(),
            imdb_id: movie.imdb_id,
            seasons: None,
        }));
    }

    let tv_result = state
        .tmdb
        .tv_details(id)
        .await
        .map_err(|e| (StatusCode::INTERNAL_SERVER_ERROR, e))?;

    let seasons: Vec<SeasonInfo> = tv_result
        .seasons
        .iter()
        .map(|s| SeasonInfo {
            season_number: s.season_number,
            name: s.name.clone(),
            overview: s.overview.clone(),
            poster_path: s.poster_path.clone(),
            air_date: s.air_date.clone(),
            episode_count: s.episode_count,
        })
        .collect();

    Ok(Json(TitleDetail {
        tmdb_id: tv_result.id,
        kind: "series".into(),
        title: tv_result.name,
        overview: tv_result.overview,
        poster_path: tv_result.poster_path,
        backdrop_path: tv_result.backdrop_path,
        release_year: tv_result
            .first_air_date
            .as_ref()
            .and_then(|d| d.split('-').next().and_then(|y| y.parse().ok())),
        rating: tv_result.vote_average,
        runtime: None,
        genres: tv_result.genres.iter().map(|g| g.name.clone()).collect(),
        imdb_id: tv_result.imdb_id,
        seasons: Some(seasons),
    }))
}

pub async fn get_sources(
    State(state): State<Arc<AppState>>,
    Path(id): Path<u32>,
    Query(params): Query<SourcesParams>,
) -> Result<Json<SourcesResponse>, (StatusCode, String)> {
    let title = {
        let movie_result = state.tmdb.movie_details(id).await;
        if let Ok(movie) = movie_result {
            Title::from(&movie)
        } else {
            let tv_result = state
                .tmdb
                .tv_details(id)
                .await
                .map_err(|e| (StatusCode::INTERNAL_SERVER_ERROR, e))?;
            Title::from(&tv_result)
        }
    };

    let content_type = match title.kind {
        TitleKind::Movie => "movie",
        TitleKind::Series => "series",
    };
    let user_order = crate::db::get_source_prefs(&state.db, uuid::Uuid::nil(), content_type)
        .await
        .ok()
        .flatten()
        .and_then(|pref| serde_json::from_str(&pref.ordered_sources).ok())
        .unwrap_or_else(|| {
            vec![
                "vidsrc.sh".to_string(),
                "screenscape.me".to_string(),
                "vsembed.su".to_string(),
                "proton.narl.io".to_string(),
                "peachify.net".to_string(),
                "vidfast.vc".to_string(),
                "aether.st".to_string(),
                "vidnest.fun".to_string(),
                "vidrift.net".to_string(),
                "devideosrc.co".to_string(),
                "frembed.rest".to_string(),
                "on.kinohub.vip".to_string(),
                "vidsrc.to".to_string(),
                "mediafusion.mhdzumair".to_string(),
                "vidsrc.mov".to_string(),
                "youplex.site".to_string(),
                "7movies.ws".to_string(),
                "vidora.ac".to_string(),
                "flystream.net".to_string(),
                "watchmode.com".to_string(),
                "vixsrc.to".to_string(),
                "vidlink.pro".to_string(),
            ]
        });

    let mut resolver = state.resolver.write().await;
    let result = resolver
        .resolve(&title, params.season, params.episode, &user_order)
        .await;

    match result {
        ResolveResult::Found(candidate) => {
            crate::db::update_source_health(
                &state.db,
                &candidate.provider,
                true,
                candidate.latency_ms.unwrap_or(0),
            )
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
        ResolveResult::AllProvidersFailed => Err((
            StatusCode::SERVICE_UNAVAILABLE,
            "All providers failed".into(),
        )),
    }
}

pub async fn get_source_health(State(state): State<Arc<AppState>>) -> Json<Vec<SourceHealth>> {
    let resolver = state.resolver.read().await;
    let health_stats = resolver.health_stats();
    let sources = resolver.providers();

    let mut result = Vec::new();
    for name in sources {
        let health = health_stats
            .iter()
            .find(|(n, _)| n == &name)
            .map(|(_, h)| h)
            .cloned()
            .unwrap_or_default();
        result.push(SourceHealth {
            name,
            success_count: health.success_count,
            fail_count: health.fail_count,
            avg_latency_ms: health.avg_latency_ms,
            last_checked: health
                .last_checked
                .map(|t| t.elapsed().unwrap_or_default().as_secs().to_string()),
        });
    }
    Json(result)
}

pub async fn reorder_sources(
    State(state): State<Arc<AppState>>,
    axum::Extension(session): axum::Extension<Session>,
    Json(payload): Json<ReorderSourcesRequest>,
) -> Result<Json<serde_json::Value>, (StatusCode, String)> {
    let mut resolver = state.resolver.write().await;
    resolver.set_order(&payload.ordered_sources);

    crate::db::set_source_prefs(
        &state.db,
        session.user_id,
        &payload.content_type,
        payload.ordered_sources,
    )
    .await
    .map_err(|e| (StatusCode::INTERNAL_SERVER_ERROR, e.to_string()))?;

    Ok(Json(serde_json::json!({ "success": true })))
}

pub async fn get_watchlist(
    State(state): State<Arc<AppState>>,
    axum::Extension(session): axum::Extension<Session>,
) -> Json<Vec<WatchlistEntryResponse>> {
    let entries = crate::db::get_watchlist(&state.db, session.user_id)
        .await
        .unwrap_or_default();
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

pub async fn remove_from_watchlist(
    State(state): State<Arc<AppState>>,
    axum::Extension(session): axum::Extension<Session>,
    Path(id): Path<u32>,
) -> Result<Json<serde_json::Value>, (StatusCode, String)> {
    crate::db::remove_from_watchlist(&state.db, session.user_id, id)
        .await
        .map_err(|e| (StatusCode::INTERNAL_SERVER_ERROR, e.to_string()))?;

    Ok(Json(serde_json::json!({ "success": true })))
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
    let entries = crate::db::get_progress(&state.db, session.user_id, id)
        .await
        .unwrap_or_default();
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

/// Get all progress for continue watching
pub async fn get_all_progress(
    State(state): State<Arc<AppState>>,
    axum::Extension(session): axum::Extension<Session>,
) -> Json<Vec<ProgressResponse>> {
    let entries = crate::db::get_all_progress(&state.db, session.user_id)
        .await
        .unwrap_or_default();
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
    if payload.score < 1 || payload.score > 5 {
        return Err((
            StatusCode::BAD_REQUEST,
            "Score must be between 1 and 5".into(),
        ));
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

pub async fn get_rating(
    State(state): State<Arc<AppState>>,
    axum::Extension(session): axum::Extension<Session>,
    Path(id): Path<u32>,
) -> Result<Json<Option<RatingResponse>>, (StatusCode, String)> {
    let rating = crate::db::get_rating(&state.db, session.user_id, id)
        .await
        .map_err(|e| (StatusCode::INTERNAL_SERVER_ERROR, e.to_string()))?;
    Ok(Json(rating.map(|r| RatingResponse {
        tmdb_id: r.tmdb_id as u32,
        score: r.score as u8,
        rated_at: r.rated_at,
    })))
}

/// Recommendation endpoints
pub async fn get_recommendations_mood(
    State(state): State<Arc<AppState>>,
    axum::Extension(session): axum::Extension<Session>,
    Query(params): Query<MoodRequest>,
) -> Result<Json<Vec<RecommendationResponse>>, (StatusCode, String)> {
    let mood = match params.mood.as_str() {
        "chill" => Mood::Chill,
        "hype" => Mood::Hype,
        "scary" => Mood::Scary,
        "feel-good" => Mood::FeelGood,
        "thoughtful" => Mood::Thoughtful,
        "nostalgic" => Mood::Nostalgic,
        _ => return Err((StatusCode::BAD_REQUEST, "Invalid mood".into())),
    };

    let recommendations =
        crate::db::get_mood_based_recommendations(&state.db, session.user_id, mood, 20)
            .await
            .map_err(|e| (StatusCode::INTERNAL_SERVER_ERROR, e.to_string()))?;

    let mut results = Vec::new();
    for r in recommendations {
        let title: Title = r.into();
        results.push(RecommendationResponse {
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
            reason: format!("Based on your \"{}\" mood", mood),
            reason_type: "mood".to_string(),
            progress: None,
        });
    }

    Ok(Json(results))
}

pub async fn get_recommendations_genre(
    State(state): State<Arc<AppState>>,
    axum::Extension(session): axum::Extension<Session>,
) -> Result<Json<Vec<RecommendationResponse>>, (StatusCode, String)> {
    let recommendations =
        crate::db::get_genre_based_recommendations(&state.db, session.user_id, 20)
            .await
            .map_err(|e| (StatusCode::INTERNAL_SERVER_ERROR, e.to_string()))?;

    let mut results = Vec::new();
    for r in recommendations {
        let reason_genre = r.reason_genre.clone().unwrap_or_default();
        let avg_rating = r.avg_rating.unwrap_or(0.0);
        let title: Title = r.into();
        results.push(RecommendationResponse {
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
            reason: format!(
                "Based on your high ratings in {} ({:.1}★)",
                reason_genre, avg_rating
            ),
            reason_type: "genre".to_string(),
            progress: None,
        });
    }

    Ok(Json(results))
}

pub async fn get_recommendations_general(
    State(state): State<Arc<AppState>>,
    axum::Extension(session): axum::Extension<Session>,
) -> Result<Json<Vec<RecommendationResponse>>, (StatusCode, String)> {
    let recommendations = crate::db::get_general_recommendations(&state.db, session.user_id, 20)
        .await
        .map_err(|e| (StatusCode::INTERNAL_SERVER_ERROR, e.to_string()))?;

    let mut results = Vec::new();
    for r in recommendations {
        let title: Title = r.into();
        results.push(RecommendationResponse {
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
            reason: "Recommended for you".to_string(),
            reason_type: "general".to_string(),
            progress: None,
        });
    }

    Ok(Json(results))
}

pub async fn get_continue_watching(
    State(state): State<Arc<AppState>>,
    axum::Extension(session): axum::Extension<Session>,
) -> Result<Json<Vec<RecommendationResponse>>, (StatusCode, String)> {
    let recommendations = crate::db::get_continue_watching(&state.db, session.user_id, 20)
        .await
        .map_err(|e| (StatusCode::INTERNAL_SERVER_ERROR, e.to_string()))?;

    let mut results = Vec::new();
    for r in recommendations {
        let position = r.position_sec.unwrap_or(0) as u64;
        let duration = r.duration_sec.map(|d| d as u64);
        let progress_percent = duration
            .map(|d| (position as f32 / d as f32) * 100.0)
            .unwrap_or(0.0);
        let season = r.season.map(|s| s as u32);
        let episode = r.episode.map(|e| e as u32);
        let title: Title = r.into();

        results.push(RecommendationResponse {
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
            reason: "Continue watching".to_string(),
            reason_type: "continue".to_string(),
            progress: Some(ContinueProgress {
                position_sec: position,
                duration_sec: duration,
                season,
                episode,
                progress_percent,
            }),
        });
    }

    Ok(Json(results))
}

/// Trakt integration endpoints
pub async fn trakt_auth(
    State(state): State<Arc<AppState>>,
    axum::Extension(session): axum::Extension<Session>,
    Json(payload): Json<TraktAuthRequest>,
) -> Result<Json<TraktAuthResponse>, (StatusCode, String)> {
    let client_id = std::env::var("TRAKT_CLIENT_ID").map_err(|_| {
        (
            StatusCode::INTERNAL_SERVER_ERROR,
            "TRAKT_CLIENT_ID not set".into(),
        )
    })?;
    let client_secret = std::env::var("TRAKT_CLIENT_SECRET").map_err(|_| {
        (
            StatusCode::INTERNAL_SERVER_ERROR,
            "TRAKT_CLIENT_SECRET not set".into(),
        )
    })?;
    let redirect_uri = std::env::var("TRAKT_REDIRECT_URI")
        .unwrap_or_else(|_| "http://localhost:3000/auth/trakt/callback".to_string());

    let client = reqwest::Client::new();
    let resp = client
        .post("https://api.trakt.tv/oauth/token")
        .json(&serde_json::json!({
            "code": payload.code,
            "client_id": client_id,
            "client_secret": client_secret,
            "redirect_uri": redirect_uri,
            "grant_type": "authorization_code",
        }))
        .send()
        .await
        .map_err(|e| (StatusCode::INTERNAL_SERVER_ERROR, e.to_string()))?;

    if !resp.status().is_success() {
        let text = resp.text().await.unwrap_or_default();
        return Ok(Json(TraktAuthResponse {
            success: false,
            message: format!("Trakt auth failed: {}", text),
        }));
    }

    let token_resp: bas_common::TraktTokenResponse = resp
        .json()
        .await
        .map_err(|e| (StatusCode::INTERNAL_SERVER_ERROR, e.to_string()))?;

    crate::db::update_user_trakt_tokens(&state.db, session.user_id, &token_resp)
        .await
        .map_err(|e| (StatusCode::INTERNAL_SERVER_ERROR, e.to_string()))?;

    Ok(Json(TraktAuthResponse {
        success: true,
        message: "Trakt connected successfully".to_string(),
    }))
}

pub async fn trakt_sync(
    State(state): State<Arc<AppState>>,
    axum::Extension(session): axum::Extension<Session>,
    Json(payload): Json<TraktSyncRequest>,
) -> Result<Json<TraktSyncResponse>, (StatusCode, String)> {
    let trakt_token = crate::db::get_user_trakt_token(&state.db, session.user_id)
        .await
        .map_err(|e| (StatusCode::INTERNAL_SERVER_ERROR, e.to_string()))?
        .ok_or((StatusCode::BAD_REQUEST, "Trakt not connected".into()))?;

    let client = reqwest::Client::new();
    let mut errors = Vec::new();
    let mut watchlist_synced = 0;
    let mut ratings_synced = 0;
    let mut progress_synced = 0;

    if payload.sync_watchlist {
        match sync_trakt_watchlist(&client, &state.db, session.user_id, &trakt_token).await {
            Ok(count) => watchlist_synced = count,
            Err(e) => errors.push(format!("Watchlist sync failed: {}", e)),
        }
    }

    if payload.sync_ratings {
        match sync_trakt_ratings(&client, &state.db, session.user_id, &trakt_token).await {
            Ok(count) => ratings_synced = count,
            Err(e) => errors.push(format!("Ratings sync failed: {}", e)),
        }
    }

    if payload.sync_progress {
        match sync_trakt_progress(&client, &state.db, session.user_id, &trakt_token).await {
            Ok(count) => progress_synced = count,
            Err(e) => errors.push(format!("Progress sync failed: {}", e)),
        }
    }

    Ok(Json(TraktSyncResponse {
        success: errors.is_empty(),
        watchlist_synced,
        ratings_synced,
        progress_synced,
        errors,
    }))
}

async fn sync_trakt_watchlist(
    client: &reqwest::Client,
    db: &sqlx::sqlite::SqlitePool,
    user_id: Uuid,
    token: &str,
) -> Result<u32, String> {
    let mut synced = 0;

    // Movies watchlist
    let movies_resp = client
        .get("https://api.trakt.tv/sync/watchlist/movies")
        .header("Authorization", format!("Bearer {}", token))
        .header("trakt-api-version", "2")
        .header(
            "trakt-api-key",
            std::env::var("TRAKT_CLIENT_ID").map_err(|_| "TRAKT_CLIENT_ID not set")?,
        )
        .send()
        .await
        .map_err(|e| e.to_string())?;

    if movies_resp.status().is_success() {
        let movies: Vec<bas_common::TraktWatchlistMovie> =
            movies_resp.json().await.map_err(|e| e.to_string())?;
        for item in movies {
            if let Some(tmdb_id) = item.movie.ids.tmdb {
                let status = bas_common::WatchlistStatus::PlanToWatch;
                crate::db::add_to_watchlist(db, user_id, tmdb_id, status)
                    .await
                    .map_err(|e| e.to_string())?;
                synced += 1;
            }
        }
    }

    // Shows watchlist
    let shows_resp = client
        .get("https://api.trakt.tv/sync/watchlist/shows")
        .header("Authorization", format!("Bearer {}", token))
        .header("trakt-api-version", "2")
        .header(
            "trakt-api-key",
            std::env::var("TRAKT_CLIENT_ID").map_err(|_| "TRAKT_CLIENT_ID not set")?,
        )
        .send()
        .await
        .map_err(|e| e.to_string())?;

    if shows_resp.status().is_success() {
        let shows: Vec<bas_common::TraktWatchlistShow> =
            shows_resp.json().await.map_err(|e| e.to_string())?;
        for item in shows {
            if let Some(tmdb_id) = item.show.ids.tmdb {
                let status = bas_common::WatchlistStatus::PlanToWatch;
                crate::db::add_to_watchlist(db, user_id, tmdb_id, status)
                    .await
                    .map_err(|e| e.to_string())?;
                synced += 1;
            }
        }
    }

    Ok(synced)
}

async fn sync_trakt_ratings(
    client: &reqwest::Client,
    db: &sqlx::sqlite::SqlitePool,
    user_id: Uuid,
    token: &str,
) -> Result<u32, String> {
    let mut synced = 0;

    // Movie ratings
    let movies_resp = client
        .get("https://api.trakt.tv/sync/ratings/movies")
        .header("Authorization", format!("Bearer {}", token))
        .header("trakt-api-version", "2")
        .header(
            "trakt-api-key",
            std::env::var("TRAKT_CLIENT_ID").map_err(|_| "TRAKT_CLIENT_ID not set")?,
        )
        .send()
        .await
        .map_err(|e| e.to_string())?;

    if movies_resp.status().is_success() {
        let ratings: Vec<bas_common::TraktRating> =
            movies_resp.json().await.map_err(|e| e.to_string())?;
        for item in ratings {
            if let Some(movie) = item.movie
                && let Some(tmdb_id) = movie.ids.tmdb
            {
                // Convert Trakt 1-10 to 1-5
                let score = ((item.rating as f32 / 10.0) * 5.0).round() as u8;
                let score = score.clamp(1, 5);
                crate::db::add_rating(db, user_id, tmdb_id, score)
                    .await
                    .map_err(|e| e.to_string())?;
                synced += 1;
            }
        }
    }

    // Show ratings
    let shows_resp = client
        .get("https://api.trakt.tv/sync/ratings/shows")
        .header("Authorization", format!("Bearer {}", token))
        .header("trakt-api-version", "2")
        .header(
            "trakt-api-key",
            std::env::var("TRAKT_CLIENT_ID").map_err(|_| "TRAKT_CLIENT_ID not set")?,
        )
        .send()
        .await
        .map_err(|e| e.to_string())?;

    if shows_resp.status().is_success() {
        let ratings: Vec<bas_common::TraktRating> =
            shows_resp.json().await.map_err(|e| e.to_string())?;
        for item in ratings {
            if let Some(show) = item.show
                && let Some(tmdb_id) = show.ids.tmdb
            {
                let score = ((item.rating as f32 / 10.0) * 5.0).round() as u8;
                let score = score.clamp(1, 5);
                crate::db::add_rating(db, user_id, tmdb_id, score)
                    .await
                    .map_err(|e| e.to_string())?;
                synced += 1;
            }
        }
    }

    Ok(synced)
}

async fn sync_trakt_progress(
    client: &reqwest::Client,
    db: &sqlx::sqlite::SqlitePool,
    user_id: Uuid,
    token: &str,
) -> Result<u32, String> {
    let mut synced = 0;

    let progress_resp = client
        .get("https://api.trakt.tv/sync/playback/movies")
        .header("Authorization", format!("Bearer {}", token))
        .header("trakt-api-version", "2")
        .header(
            "trakt-api-key",
            std::env::var("TRAKT_CLIENT_ID").map_err(|_| "TRAKT_CLIENT_ID not set")?,
        )
        .send()
        .await
        .map_err(|e| e.to_string())?;

    if progress_resp.status().is_success() {
        let progress: Vec<bas_common::TraktProgress> =
            progress_resp.json().await.map_err(|e| e.to_string())?;
        for item in progress {
            if let Some(movie) = &item.movie
                && let Some(tmdb_id) = movie.ids.tmdb
            {
                let duration_estimate = movie.year as u64 * 3600;
                let position_sec = (item.progress * duration_estimate as f32) as u64;
                let duration_sec = Some(duration_estimate);
                crate::db::update_progress(
                    db,
                    user_id,
                    tmdb_id,
                    None,
                    None,
                    position_sec,
                    duration_sec,
                )
                .await
                .map_err(|e| e.to_string())?;
                synced += 1;
            }
        }
    }

    // Show progress (episodes)
    let shows_resp = client
        .get("https://api.trakt.tv/sync/playback/shows")
        .header("Authorization", format!("Bearer {}", token))
        .header("trakt-api-version", "2")
        .header(
            "trakt-api-key",
            std::env::var("TRAKT_CLIENT_ID").map_err(|_| "TRAKT_CLIENT_ID not set")?,
        )
        .send()
        .await
        .map_err(|e| e.to_string())?;

    if shows_resp.status().is_success() {
        let progress: Vec<bas_common::TraktProgress> =
            shows_resp.json().await.map_err(|e| e.to_string())?;
        for item in progress {
            if let Some(show) = item.show
                && let Some(tmdb_id) = show.ids.tmdb
                && let Some(episode) = item.episode
            {
                let position_sec = (item.progress * 3600.0) as u64; // estimate
                let duration_sec = Some(3600);
                crate::db::update_progress(
                    db,
                    user_id,
                    tmdb_id,
                    Some(episode.season),
                    Some(episode.number),
                    position_sec,
                    duration_sec,
                )
                .await
                .map_err(|e| e.to_string())?;
                synced += 1;
            }
        }
    }

    Ok(synced)
}

pub async fn set_mood(
    State(state): State<Arc<AppState>>,
    axum::Extension(session): axum::Extension<Session>,
    Json(payload): Json<MoodRequest>,
) -> Result<Json<serde_json::Value>, (StatusCode, String)> {
    let mood = match payload.mood.as_str() {
        "chill" => Mood::Chill,
        "hype" => Mood::Hype,
        "scary" => Mood::Scary,
        "feel-good" => Mood::FeelGood,
        "thoughtful" => Mood::Thoughtful,
        "nostalgic" => Mood::Nostalgic,
        _ => return Err((StatusCode::BAD_REQUEST, "Invalid mood".into())),
    };

    crate::db::set_user_mood(&state.db, session.user_id, mood)
        .await
        .map_err(|e| (StatusCode::INTERNAL_SERVER_ERROR, e.to_string()))?;

    Ok(Json(
        serde_json::json!({ "success": true, "mood": payload.mood }),
    ))
}

pub async fn get_mood(
    State(state): State<Arc<AppState>>,
    axum::Extension(session): axum::Extension<Session>,
) -> Result<Json<Option<String>>, (StatusCode, String)> {
    let mood = crate::db::get_user_mood(&state.db, session.user_id)
        .await
        .map_err(|e| (StatusCode::INTERNAL_SERVER_ERROR, e.to_string()))?;
    Ok(Json(mood.map(|m| m.to_string())))
}

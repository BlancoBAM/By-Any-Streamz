use crate::types::{
    AuthRequest, AuthResponse, LoginRequest, MoodRequest, MoodResponse,
    ProgressEntry, RecommendationResponse, ReorderSourcesRequest, SearchResult, SourceCandidate,
    SourceHealth, TitleDetail, TraktSyncResponse, TrendingResponse, WatchlistEntry,
};
use gloo_net::http::Request;

pub async fn fetch_search(query: &str) -> Result<Vec<SearchResult>, String> {
    let url = format!("/api/search?q={}", query);
    let resp = Request::get(&url)
        .send()
        .await
        .map_err(|e| format!("Request failed: {}", e))?;

    if !resp.ok() {
        return Err(format!("HTTP error: {}", resp.status()));
    }

    resp.json()
        .await
        .map_err(|e| format!("JSON parse failed: {}", e))
}

pub async fn fetch_title_detail(id: u32) -> Result<Option<TitleDetail>, String> {
    let url = format!("/api/title/{}", id);
    let resp = Request::get(&url)
        .send()
        .await
        .map_err(|e| format!("Request failed: {}", e))?;

    if !resp.ok() {
        return Err(format!("HTTP error: {}", resp.status()));
    }

    resp.json()
        .await
        .map_err(|e| format!("JSON parse failed: {}", e))
}

pub async fn fetch_sources(id: u32) -> Result<Vec<SourceCandidate>, String> {
    let url = format!("/api/sources/{}", id);
    let resp = Request::get(&url)
        .send()
        .await
        .map_err(|e| format!("Request failed: {}", e))?;

    if !resp.ok() {
        return Err(format!("HTTP error: {}", resp.status()));
    }

    resp.json()
        .await
        .map_err(|e| format!("JSON parse failed: {}", e))
}

pub async fn fetch_trending() -> Result<TrendingResponse, String> {
    let resp = Request::get("/api/trending")
        .send()
        .await
        .map_err(|e| format!("Request failed: {}", e))?;

    if !resp.ok() {
        return Err(format!("HTTP error: {}", resp.status()));
    }

    resp.json()
        .await
        .map_err(|e| format!("JSON parse failed: {}", e))
}

// Auth API
pub async fn api_register(req: AuthRequest) -> Result<AuthResponse, String> {
    let resp = Request::post("/api/auth/register")
        .json(&req)
        .map_err(|e| format!("JSON serialize failed: {}", e))?
        .send()
        .await
        .map_err(|e| format!("Request failed: {}", e))?;

    resp.json()
        .await
        .map_err(|e| format!("JSON parse failed: {}", e))
}

pub async fn api_login(req: LoginRequest) -> Result<AuthResponse, String> {
    let resp = Request::post("/api/auth/login")
        .json(&req)
        .map_err(|e| format!("JSON serialize failed: {}", e))?
        .send()
        .await
        .map_err(|e| format!("Request failed: {}", e))?;

    resp.json()
        .await
        .map_err(|e| format!("JSON parse failed: {}", e))
}

pub async fn api_logout() -> Result<AuthResponse, String> {
    let resp = Request::post("/api/auth/logout")
        .send()
        .await
        .map_err(|e| format!("Request failed: {}", e))?;

    resp.json()
        .await
        .map_err(|e| format!("JSON parse failed: {}", e))
}

// Watchlist API
pub async fn fetch_watchlist() -> Result<Vec<WatchlistEntry>, String> {
    let resp = Request::get("/api/watchlist")
        .send()
        .await
        .map_err(|e| format!("Request failed: {}", e))?;

    if !resp.ok() {
        return Err(format!("HTTP error: {}", resp.status()));
    }

    resp.json()
        .await
        .map_err(|e| format!("JSON parse failed: {}", e))
}

pub async fn remove_from_watchlist(tmdb_id: u32) -> Result<(), String> {
    let url = format!("/api/watchlist/{}", tmdb_id);
    let resp = Request::delete(&url)
        .send()
        .await
        .map_err(|e| format!("Request failed: {}", e))?;

    if !resp.ok() {
        return Err(format!("HTTP error: {}", resp.status()));
    }

    Ok(())
}

// Progress API
pub async fn fetch_all_progress() -> Result<Vec<ProgressEntry>, String> {
    let resp = Request::get("/api/progress/all")
        .send()
        .await
        .map_err(|e| format!("Request failed: {}", e))?;

    if !resp.ok() {
        return Err(format!("HTTP error: {}", resp.status()));
    }

    resp.json()
        .await
        .map_err(|e| format!("JSON parse failed: {}", e))
}

// Recommendation API
pub async fn fetch_mood_recommendations(mood: &str) -> Result<Vec<RecommendationResponse>, String> {
    let url = format!("/api/recommendations/mood?mood={}", mood);
    let resp = Request::get(&url)
        .send()
        .await
        .map_err(|e| format!("Request failed: {}", e))?;

    if !resp.ok() {
        return Err(format!("HTTP error: {}", resp.status()));
    }

    resp.json()
        .await
        .map_err(|e| format!("JSON parse failed: {}", e))
}

pub async fn fetch_genre_recommendations() -> Result<Vec<RecommendationResponse>, String> {
    let resp = Request::get("/api/recommendations/genre")
        .send()
        .await
        .map_err(|e| format!("Request failed: {}", e))?;

    if !resp.ok() {
        return Err(format!("HTTP error: {}", resp.status()));
    }

    resp.json()
        .await
        .map_err(|e| format!("JSON parse failed: {}", e))
}

pub async fn fetch_general_recommendations() -> Result<Vec<RecommendationResponse>, String> {
    let resp = Request::get("/api/recommendations/general")
        .send()
        .await
        .map_err(|e| format!("Request failed: {}", e))?;

    if !resp.ok() {
        return Err(format!("HTTP error: {}", resp.status()));
    }

    resp.json()
        .await
        .map_err(|e| format!("JSON parse failed: {}", e))
}

pub async fn fetch_continue_watching() -> Result<Vec<RecommendationResponse>, String> {
    let resp = Request::get("/api/recommendations/continue")
        .send()
        .await
        .map_err(|e| format!("Request failed: {}", e))?;

    if !resp.ok() {
        return Err(format!("HTTP error: {}", resp.status()));
    }

    resp.json()
        .await
        .map_err(|e| format!("JSON parse failed: {}", e))
}

// Trakt API
pub async fn trakt_sync() -> Result<TraktSyncResponse, String> {
    let resp = Request::post("/api/trakt/sync")
        .send()
        .await
        .map_err(|e| format!("Request failed: {}", e))?;

    resp.json()
        .await
        .map_err(|e| format!("JSON parse failed: {}", e))
}

// Mood API
pub async fn set_mood(req: MoodRequest) -> Result<MoodResponse, String> {
    let resp = Request::post("/api/mood")
        .json(&req)
        .map_err(|e| format!("JSON serialize failed: {}", e))?
        .send()
        .await
        .map_err(|e| format!("Request failed: {}", e))?;

    resp.json()
        .await
        .map_err(|e| format!("JSON parse failed: {}", e))
}

pub async fn get_mood() -> Result<MoodResponse, String> {
    let resp = Request::get("/api/mood")
        .send()
        .await
        .map_err(|e| format!("Request failed: {}", e))?;

    resp.json()
        .await
        .map_err(|e| format!("JSON parse failed: {}", e))
}

// Source health API
pub async fn fetch_source_health() -> Result<Vec<SourceHealth>, String> {
    let resp = Request::get("/api/sources")
        .send()
        .await
        .map_err(|e| format!("Request failed: {}", e))?;

    if !resp.ok() {
        return Err(format!("HTTP error: {}", resp.status()));
    }

    resp.json()
        .await
        .map_err(|e| format!("JSON parse failed: {}", e))
}

pub async fn reorder_sources(req: ReorderSourcesRequest) -> Result<(), String> {
    let resp = Request::post("/api/sources/reorder")
        .json(&req)
        .map_err(|e| format!("JSON serialize failed: {}", e))?
        .send()
        .await
        .map_err(|e| format!("Request failed: {}", e))?;

    if !resp.ok() {
        return Err(format!("HTTP error: {}", resp.status()));
    }

    Ok(())
}

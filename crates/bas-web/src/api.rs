use crate::types::{SearchResult, TitleDetail, SourceCandidate, TrendingResponse, Genre, ListResponse, WatchlistEntry, WatchlistRequest, ProgressEntry, ProgressRequest, RatingEntry, RatingRequest, RecommendationResponse, TraktAuthRequest, TraktAuthResponse, TraktSyncResponse, MoodRequest, MoodResponse, AuthRequest, LoginRequest, AuthResponse, SourceHealth, ReorderSourcesRequest};
use gloo_net::http::Request;
use wasm_bindgen_futures::spawn_local;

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

pub async fn fetch_featured() -> Result<Vec<SearchResult>, String> {
    let resp = Request::get("/api/featured")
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

pub async fn fetch_by_genre(genre: &str) -> Result<Vec<SearchResult>, String> {
    let url = format!("/api/genre/{}", genre);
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

pub async fn fetch_by_mood(mood: &str) -> Result<Vec<SearchResult>, String> {
    let url = format!("/api/mood/{}", mood);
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

pub async fn fetch_genres() -> Result<Vec<Genre>, String> {
    let resp = Request::get("/api/genres")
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

pub async fn fetch_movies_list(genre: Option<&str>, sort: Option<&str>, page: Option<u32>) -> Result<ListResponse, String> {
    let mut url = "/api/movies?".to_string();
    if let Some(g) = genre { url.push_str(&format!("genre={}&", g)); }
    if let Some(s) = sort { url.push_str(&format!("sort={}&", s)); }
    if let Some(p) = page { url.push_str(&format!("page={}", p)); }
    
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

pub async fn fetch_tv_list(genre: Option<&str>, sort: Option<&str>, page: Option<u32>) -> Result<ListResponse, String> {
    let mut url = "/api/tv?".to_string();
    if let Some(g) = genre { url.push_str(&format!("genre={}&", g)); }
    if let Some(s) = sort { url.push_str(&format!("sort={}&", s)); }
    if let Some(p) = page { url.push_str(&format!("page={}", p)); }
    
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

pub async fn add_to_watchlist(req: WatchlistRequest) -> Result<WatchlistEntry, String> {
    let resp = Request::post("/api/watchlist")
        .json(&req)
        .map_err(|e| format!("JSON serialize failed: {}", e))?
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
pub async fn fetch_progress(tmdb_id: u32, season: Option<u32>, episode: Option<u32>) -> Result<Option<ProgressEntry>, String> {
    let mut url = format!("/api/progress/{}", tmdb_id);
    if season.is_some() || episode.is_some() {
        url.push_str("?");
        if let Some(s) = season { url.push_str(&format!("season={}&", s)); }
        if let Some(e) = episode { url.push_str(&format!("episode={}", e)); }
    }
    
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

pub async fn update_progress(req: ProgressRequest) -> Result<ProgressEntry, String> {
    let resp = Request::post("/api/progress")
        .json(&req)
        .map_err(|e| format!("JSON serialize failed: {}", e))?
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

// Rating API (1-5 stars)
pub async fn add_rating(req: RatingRequest) -> Result<RatingEntry, String> {
    let resp = Request::post("/api/rating")
        .json(&req)
        .map_err(|e| format!("JSON serialize failed: {}", e))?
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

pub async fn fetch_rating(tmdb_id: u32) -> Result<Option<RatingEntry>, String> {
    let url = format!("/api/rating/{}", tmdb_id);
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
pub async fn trakt_auth(req: TraktAuthRequest) -> Result<TraktAuthResponse, String> {
    let resp = Request::post("/api/trakt/auth")
        .json(&req)
        .map_err(|e| format!("JSON serialize failed: {}", e))?
        .send()
        .await
        .map_err(|e| format!("Request failed: {}", e))?;
    
    resp.json()
        .await
        .map_err(|e| format!("JSON parse failed: {}", e))
}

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
use crate::types::{SearchResult, TitleDetail, SourceCandidate, TrendingResponse, Genre, ListResponse};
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
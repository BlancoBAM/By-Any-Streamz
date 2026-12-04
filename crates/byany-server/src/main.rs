use axum::{
    middleware,
    routing::{get, get_service, post},
    Router,
};
use byany_core::SourceResolver;
use sqlx::sqlite::SqlitePool;
use std::net::SocketAddr;
use std::sync::Arc;
use tokio::sync::RwLock;
use tower_http::services::ServeDir;
use tracing_subscriber;

mod api;
mod auth;
mod db;

use api::{get_sources, search, title_detail, trending, genres, movies_list, tv_list};
use auth::{auth_middleware, login, logout, register};
use api::{add_rating, add_to_watchlist, get_progress, get_watchlist, update_progress};

pub struct AppState {
    pub db: SqlitePool,
    pub resolver: RwLock<SourceResolver>,
}

#[tokio::main]
async fn main() {
    tracing_subscriber::fmt::init();

    let db = SqlitePool::connect("sqlite:data/bamwood.sqlite")
        .await
        .expect("db connect");
    sqlx::migrate!("./migrations").run(&db).await.expect("migrations");

    let resolver = SourceResolver::default();
    let state = Arc::new(AppState {
        db,
        resolver: RwLock::new(resolver),
    });

    // Protected routes requiring authentication
    let protected_routes = Router::new()
        .route("/api/watchlist", get(get_watchlist).post(add_to_watchlist))
        .route("/api/progress", post(update_progress))
        .route("/api/progress/{id}", get(get_progress))
        .route("/api/rating", post(add_rating))
        .route("/api/auth/logout", post(logout))
        .layer(middleware::from_fn_with_state(state.clone(), auth_middleware));

    // Public routes
    let public_routes = Router::new()
        .route("/api/health", get(health))
        .route("/api/search", get(search))
        .route("/api/trending", get(trending))
        .route("/api/genres", get(genres))
        .route("/api/movies", get(movies_list))
        .route("/api/tv", get(tv_list))
        .route("/api/title/{id}", get(title_detail))
        .route("/api/sources/{id}", get(get_sources))
        .route("/api/auth/register", post(register))
        .route("/api/auth/login", post(login));

    let app = Router::new()
        .merge(public_routes)
        .merge(protected_routes)
        .fallback_service(get_service(ServeDir::new(".").append_index_html_on_directories(true)))
        .with_state(state);

    let listener = tokio::net::TcpListener::bind("0.0.0.0:3000").await.unwrap();
    tracing::info!("listening on http://0.0.0.0:3000");
    axum::serve(listener, app).await.unwrap();
}

async fn health() -> &'static str {
    "ok"
}
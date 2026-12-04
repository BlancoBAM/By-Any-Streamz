use axum::{
    middleware,
    routing::{delete, get, get_service, post},
    Router,
};
use byany_core::SourceResolver;
use byany_core::providers::{VidsrcSh, ScreenscapeMe, VsEmbedSu, ProtonNarlIo, PeachifyNet};
use sqlx::sqlite::SqlitePool;
use std::net::SocketAddr;
use std::sync::Arc;
use tokio::sync::RwLock;
use tower_http::services::ServeDir;
use tracing_subscriber;

mod api;
mod auth;
mod db;
mod tmdb;

use api::{get_sources, search, title_detail, trending, genres, movies_list, tv_list, get_source_health, reorder_sources, get_recommendations_mood, get_recommendations_genre, get_recommendations_general, get_continue_watching, get_all_progress, get_rating, remove_from_watchlist, trakt_auth, trakt_sync, set_mood, get_mood};
use auth::{auth_middleware, login, logout, register};
use api::{add_rating, add_to_watchlist, get_progress, get_watchlist, update_progress};
use tmdb::TmdbClient;

pub struct AppState {
    pub db: SqlitePool,
    pub resolver: RwLock<SourceResolver>,
    pub tmdb: TmdbClient,
}

#[tokio::main]
async fn main() {
    tracing_subscriber::fmt::init();

    let db = SqlitePool::connect("sqlite:data/bamwood.sqlite")
        .await
        .expect("db connect");
    sqlx::migrate!("./migrations").run(&db).await.expect("migrations");

    let tmdb_api_key = std::env::var("TMDB_API_KEY").expect("TMDB_API_KEY must be set");
    let tmdb = TmdbClient::new(tmdb_api_key);

    let mut resolver = SourceResolver::default();
    resolver.register_provider(Box::new(VidsrcSh));
    resolver.register_provider(Box::new(ScreenscapeMe));
    resolver.register_provider(Box::new(VsEmbedSu));
    resolver.register_provider(Box::new(ProtonNarlIo));
    resolver.register_provider(Box::new(PeachifyNet));

    let state = Arc::new(AppState {
        db,
        resolver: RwLock::new(resolver),
        tmdb,
    });

    // Protected routes requiring authentication
    let protected_routes = Router::new()
        .route("/api/watchlist", get(get_watchlist).post(add_to_watchlist))
        .route("/api/watchlist/{id}", delete(remove_from_watchlist))
        .route("/api/progress", post(update_progress))
        .route("/api/progress/{id}", get(get_progress))
        .route("/api/progress/all", get(get_all_progress))
        .route("/api/rating", post(add_rating))
        .route("/api/rating/{id}", get(get_rating))
        .route("/api/auth/logout", post(logout))
        .route("/api/recommendations/mood", get(get_recommendations_mood))
        .route("/api/recommendations/genre", get(get_recommendations_genre))
        .route("/api/recommendations/general", get(get_recommendations_general))
        .route("/api/recommendations/continue", get(get_continue_watching))
        .route("/api/trakt/auth", post(trakt_auth))
        .route("/api/trakt/sync", post(trakt_sync))
        .route("/api/mood", post(set_mood).get(get_mood))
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
        .route("/api/sources", get(get_source_health))
        .route("/api/sources/reorder", post(reorder_sources))
        .route("/api/auth/register", post(register))
        .route("/api/auth/login", post(login));

    let app = Router::new()
        .merge(public_routes)
        .merge(protected_routes)
        .fallback_service(get_service(ServeDir::new(".").append_index_html_on_directories(true)))
        .with_state(state);

    let port = std::env::var("PORT").unwrap_or_else(|_| "3000".to_string());
    let addr = format!("0.0.0.0:{}", port);
    let listener = tokio::net::TcpListener::bind(&addr).await.unwrap();
    tracing::info!("listening on http://{}", addr);
    axum::serve(listener, app).await.unwrap();
}

async fn health() -> &'static str {
    "ok"
}
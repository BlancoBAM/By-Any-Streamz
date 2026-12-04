use axum::{
    Router, middleware,
    routing::{delete, get, get_service, post},
};
use bas_core::SourceResolver;
use bas_core::providers::{PeachifyNet, ProtonNarlIo, ScreenscapeMe, VidsrcSh, VsEmbedSu};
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

use api::{add_rating, add_to_watchlist, get_progress, get_watchlist, update_progress};
use api::{
    genres, get_all_progress, get_continue_watching, get_mood, get_rating,
    get_recommendations_general, get_recommendations_genre, get_recommendations_mood,
    get_source_health, get_sources, movies_list, remove_from_watchlist, reorder_sources, search,
    set_mood, title_detail, trakt_auth, trakt_sync, trending, tv_list,
};
use auth::{auth_middleware, login, logout, register};
use tmdb::TmdbClient;

pub struct AppState {
    pub db: SqlitePool,
    pub resolver: RwLock<SourceResolver>,
    pub tmdb: TmdbClient,
}

#[tokio::main]
async fn main() {
    tracing_subscriber::fmt::init();

    let db = SqlitePool::connect("sqlite:data/bas.sqlite")
        .await
        .expect("db connect");
    sqlx::migrate!("./migrations")
        .run(&db)
        .await
        .expect("migrations");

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
        .route(
            "/api/recommendations/general",
            get(get_recommendations_general),
        )
        .route("/api/recommendations/continue", get(get_continue_watching))
        .route("/api/trakt/auth", post(trakt_auth))
        .route("/api/trakt/sync", post(trakt_sync))
        .route("/api/mood", post(set_mood).get(get_mood))
        .layer(middleware::from_fn_with_state(
            state.clone(),
            auth_middleware,
        ));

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
        .fallback_service(get_service(
            ServeDir::new(".").append_index_html_on_directories(true),
        ))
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

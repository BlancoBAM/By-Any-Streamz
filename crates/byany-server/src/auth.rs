use axum::{
    extract::{State, Request},
    http::StatusCode,
    middleware::Next,
    response::{IntoResponse, Response},
    Json,
};
use bcrypt::{hash, verify, DEFAULT_COST};
use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};
use std::sync::Arc;
use tower_cookies::{Cookie, Cookies};
use uuid::Uuid;

use crate::AppState;
use byany_common::UserRole;

const SESSION_COOKIE_NAME: &str = "bamwood_session";
const SESSION_DURATION_HOURS: i64 = 24 * 30; // 30 days

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Session {
    pub user_id: Uuid,
    pub username: String,
    pub role: UserRole,
    pub expires_at: DateTime<Utc>,
}

#[derive(Deserialize)]
pub struct RegisterRequest {
    pub username: String,
    pub email: Option<String>,
    pub password: String,
    pub role: Option<UserRole>,
}

#[derive(Deserialize)]
pub struct LoginRequest {
    pub username: String,
    pub password: String,
}

#[derive(Serialize)]
pub struct AuthResponse {
    pub user_id: Uuid,
    pub username: String,
    pub role: UserRole,
}

pub async fn register(
    State(state): State<Arc<AppState>>,
    Json(payload): Json<RegisterRequest>,
) -> Result<Json<AuthResponse>, (StatusCode, String)> {
    if payload.password.len() < 4 {
        return Err((StatusCode::BAD_REQUEST, "Password must be at least 4 characters".into()));
    }

    let password_hash = hash(&payload.password, DEFAULT_COST).map_err(|e| {
        tracing::error!("bcrypt hash error: {}", e);
        (StatusCode::INTERNAL_SERVER_ERROR, "Failed to hash password".into())
    })?;

    let user_id = Uuid::new_v4();
    let role = payload.role.unwrap_or(UserRole::Adult);
    let now = Utc::now();

    sqlx::query(
        "INSERT INTO users (id, username, email, password_hash, role, created_at) VALUES (?, ?, ?, ?, ?, ?)"
    )
    .bind(user_id.to_string())
    .bind(&payload.username)
    .bind(&payload.email)
    .bind(&password_hash)
    .bind(role.to_string().to_lowercase())
    .bind(now.to_rfc3339())
    .execute(&state.db)
    .await
    .map_err(|e| {
        if e.to_string().contains("UNIQUE") {
            (StatusCode::CONFLICT, "Username already exists".into())
        } else {
            tracing::error!("DB error: {}", e);
            (StatusCode::INTERNAL_SERVER_ERROR, "Failed to create user".into())
        }
    })?;

    let session = Session {
        user_id,
        username: payload.username.clone(),
        role,
        expires_at: now + chrono::Duration::hours(SESSION_DURATION_HOURS),
    };
    set_session_cookie(&session).map_err(|e| {
        tracing::error!("Session cookie error: {}", e);
        (StatusCode::INTERNAL_SERVER_ERROR, "Failed to create session".into())
    })?;

    Ok(Json(AuthResponse {
        user_id,
        username: payload.username,
        role,
    }))
}

pub async fn login(
    State(state): State<Arc<AppState>>,
    Json(payload): Json<LoginRequest>,
) -> Result<Json<AuthResponse>, (StatusCode, String)> {
    let user = sqlx::query!(
        "SELECT id, username, password_hash, role FROM users WHERE username = ?",
        payload.username
    )
    .fetch_optional(&state.db)
    .await
    .map_err(|e| {
        tracing::error!("DB error: {}", e);
        (StatusCode::INTERNAL_SERVER_ERROR, "Database error".into())
    })?
    .ok_or((StatusCode::UNAUTHORIZED, "Invalid credentials".into()))?;

    let valid = verify(&payload.password, &user.password_hash).map_err(|e| {
        tracing::error!("bcrypt verify error: {}", e);
        (StatusCode::INTERNAL_SERVER_ERROR, "Authentication error".into())
    })?;

    if !valid {
        return Err((StatusCode::UNAUTHORIZED, "Invalid credentials".into()));
    }

    let role = match user.role.as_str() {
        "admin" => UserRole::Admin,
        "kids" => UserRole::Kids,
        _ => UserRole::Adult,
    };

    let session = Session {
        user_id: Uuid::parse_str(&user.id).unwrap(),
        username: user.username.clone(),
        role,
        expires_at: Utc::now() + chrono::Duration::hours(SESSION_DURATION_HOURS),
    };
    set_session_cookie(&session).map_err(|e| {
        tracing::error!("Session cookie error: {}", e);
        (StatusCode::INTERNAL_SERVER_ERROR, "Failed to create session".into())
    })?;

    Ok(Json(AuthResponse {
        user_id: session.user_id,
        username: user.username,
        role,
    }))
}

pub async fn logout(cookies: Cookies) -> impl IntoResponse {
    let mut cookie = Cookie::new(SESSION_COOKIE_NAME, "");
    cookie.set_path("/");
    cookie.set_max_age(tower_cookies::cookie::time::Duration::seconds(0));
    cookies.add(cookie);
    StatusCode::OK
}

pub async fn auth_middleware(
    State(_state): State<Arc<AppState>>,
    cookies: Cookies,
    mut request: Request,
    next: Next,
) -> Response {
    let session_cookie = cookies.get(SESSION_COOKIE_NAME);

    let session = if let Some(cookie) = session_cookie {
        let session_data = cookie.value();
        match serde_json::from_str::<Session>(session_data) {
            Ok(s) if s.expires_at > Utc::now() => Some(s),
            _ => None,
        }
    } else {
        None
    };

    if let Some(session) = session {
        request.extensions_mut().insert(session);
        next.run(request).await
    } else {
        (StatusCode::UNAUTHORIZED, "Unauthorized").into_response()
    }
}

fn set_session_cookie(session: &Session) -> Result<Cookie<'static>, serde_json::Error> {
    let value = serde_json::to_string(session)?;
    let mut cookie = Cookie::new(SESSION_COOKIE_NAME, value);
    cookie.set_path("/");
    cookie.set_http_only(true);
    cookie.set_same_site(tower_cookies::cookie::SameSite::Lax);
    cookie.set_max_age(tower_cookies::cookie::time::Duration::hours(SESSION_DURATION_HOURS));
    Ok(cookie)
}
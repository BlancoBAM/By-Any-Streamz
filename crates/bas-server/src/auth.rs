use axum::{
    Json,
    extract::{Request, State},
    http::{HeaderMap, HeaderValue, StatusCode, header},
    middleware::Next,
    response::{IntoResponse, Response},
};
use bcrypt::{DEFAULT_COST, hash, verify};
use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};
use std::sync::Arc;
use uuid::Uuid;

use crate::AppState;
use bas_common::UserRole;

const SESSION_COOKIE_NAME: &str = "bas_session";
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
    pub session: String,
}

fn session_cookie_value(session: &Session) -> String {
    serde_json::to_string(session).unwrap_or_default()
}

fn set_cookie_header(name: &str, value: &str, max_age: i64) -> HeaderValue {
    let mut cookie = format!(
        "{}={}; Path=/; HttpOnly; SameSite=Lax; Max-Age={}",
        name, value, max_age
    );
    HeaderValue::from_str(&cookie).expect("valid cookie header value")
}

fn clear_cookie_header(name: &str) -> HeaderValue {
    HeaderValue::from_str(&format!(
        "{}={}; Path=/; HttpOnly; SameSite=Lax; Max-Age=0",
        name, ""
    ))
    .expect("valid cookie header value")
}

fn extract_session_cookie(headers: &HeaderMap) -> Option<String> {
    let cookie_header = headers.get(header::COOKIE)?.to_str().ok()?;
    for part in cookie_header.split(';') {
        let part = part.trim();
        if let Some((eq_name, eq_value)) = part.split_once('=') {
            if eq_name.trim() == SESSION_COOKIE_NAME {
                return Some(eq_value.trim().to_string());
            }
        }
    }
    None
}

fn extract_session_bearer(headers: &HeaderMap) -> Option<String> {
    let auth = headers.get(header::AUTHORIZATION)?.to_str().ok()?;
    auth.strip_prefix("Bearer ").map(|t| t.to_string())
}

fn extract_session(headers: &HeaderMap) -> Option<String> {
    extract_session_cookie(headers).or_else(|| extract_session_bearer(headers))
}

pub async fn register(
    State(state): State<Arc<AppState>>,
    _headers: HeaderMap,
    Json(payload): Json<RegisterRequest>,
) -> Result<(HeaderMap, Json<AuthResponse>), (StatusCode, String)> {
    if payload.password.len() < 4 {
        return Err((
            StatusCode::BAD_REQUEST,
            "Password must be at least 4 characters".into(),
        ));
    }

    let password_hash = hash(&payload.password, DEFAULT_COST).map_err(|e| {
        tracing::error!("bcrypt hash error: {}", e);
        (
            StatusCode::INTERNAL_SERVER_ERROR,
            "Failed to hash password".into(),
        )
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
    .bind(role.to_string())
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

    let session_json = session_cookie_value(&session);

    let mut response_headers = HeaderMap::new();
    response_headers.insert(
        header::SET_COOKIE,
        set_cookie_header(
            SESSION_COOKIE_NAME,
            &session_json,
            SESSION_DURATION_HOURS * 3600,
        ),
    );

    Ok((
        response_headers,
        Json(AuthResponse {
            user_id,
            username: payload.username,
            role,
            session: session_json,
        }),
    ))
}

pub async fn login(
    State(state): State<Arc<AppState>>,
    _headers: HeaderMap,
    Json(payload): Json<LoginRequest>,
) -> Result<(HeaderMap, Json<AuthResponse>), (StatusCode, String)> {
    let row = sqlx::query_as::<_, (String, String, String, String)>(
        "SELECT id, username, password_hash, role FROM users WHERE username = ?",
    )
    .bind(&payload.username)
    .fetch_optional(&state.db)
    .await
    .map_err(|e| {
        tracing::error!("DB error: {}", e);
        (StatusCode::INTERNAL_SERVER_ERROR, "Database error".into())
    })?
    .ok_or((StatusCode::UNAUTHORIZED, "Invalid credentials".into()))?;

    let (_user_id, username, password_hash, role_str) = row;

    let valid = verify(&payload.password, &password_hash).map_err(|e| {
        tracing::error!("bcrypt verify error: {}", e);
        (
            StatusCode::INTERNAL_SERVER_ERROR,
            "Authentication error".into(),
        )
    })?;

    if !valid {
        return Err((StatusCode::UNAUTHORIZED, "Invalid credentials".into()));
    }

    let role = match role_str.as_str() {
        "admin" => UserRole::Admin,
        "kids" => UserRole::Kids,
        _ => UserRole::Adult,
    };

    let user_id = Uuid::parse_str(&_user_id).expect("valid UUID in DB");

    let session = Session {
        user_id,
        username: username.clone(),
        role,
        expires_at: Utc::now() + chrono::Duration::hours(SESSION_DURATION_HOURS),
    };

    let session_json = session_cookie_value(&session);

    let mut response_headers = HeaderMap::new();
    response_headers.insert(
        header::SET_COOKIE,
        set_cookie_header(
            SESSION_COOKIE_NAME,
            &session_json,
            SESSION_DURATION_HOURS * 3600,
        ),
    );

    Ok((
        response_headers,
        Json(AuthResponse {
            user_id: session.user_id,
            username,
            role,
            session: session_json,
        }),
    ))
}

pub async fn logout() -> Result<HeaderMap, (StatusCode, String)> {
    let mut headers = HeaderMap::new();
    headers.insert(header::SET_COOKIE, clear_cookie_header(SESSION_COOKIE_NAME));
    Ok(headers)
}

pub async fn auth_middleware(
    State(_state): State<Arc<AppState>>,
    headers: HeaderMap,
    mut request: Request,
    next: Next,
) -> Response {
    let session_data = match extract_session(&headers) {
        Some(s) => s,
        None => return (StatusCode::UNAUTHORIZED, "Unauthorized").into_response(),
    };

    let session = match serde_json::from_str::<Session>(&session_data) {
        Ok(s) if s.expires_at > Utc::now() => s,
        _ => return (StatusCode::UNAUTHORIZED, "Unauthorized").into_response(),
    };

    request.extensions_mut().insert(session);
    next.run(request).await
}

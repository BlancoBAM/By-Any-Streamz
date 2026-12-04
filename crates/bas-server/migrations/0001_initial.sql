-- 0001_initial.sql
-- Initial schema for By Any Streams (BamWood)

-- Users table
CREATE TABLE users (
    id TEXT PRIMARY KEY,
    username TEXT NOT NULL UNIQUE,
    email TEXT,
    password_hash TEXT NOT NULL,
    role TEXT NOT NULL CHECK (role IN ('admin', 'adult', 'kids')),
    parent_pin TEXT,
    trakt_token TEXT,
    created_at TEXT NOT NULL DEFAULT (datetime('now'))
);

-- Profiles table
CREATE TABLE profiles (
    id TEXT PRIMARY KEY,
    user_id TEXT NOT NULL REFERENCES users(id) ON DELETE CASCADE,
    name TEXT NOT NULL,
    is_kids INTEGER NOT NULL DEFAULT 0,
    pin TEXT,
    created_at TEXT NOT NULL DEFAULT (datetime('now'))
);

-- Titles table (TMDB metadata cache)
CREATE TABLE titles (
    tmdb_id INTEGER PRIMARY KEY,
    kind TEXT NOT NULL CHECK (kind IN ('movie', 'series')),
    title TEXT NOT NULL,
    overview TEXT,
    poster_path TEXT,
    backdrop_path TEXT,
    release_year INTEGER,
    rating REAL,
    runtime INTEGER,
    genres TEXT NOT NULL DEFAULT '[]' -- JSON array of genre strings
);

-- Watchlist table
CREATE TABLE watchlist (
    user_id TEXT NOT NULL REFERENCES users(id) ON DELETE CASCADE,
    tmdb_id INTEGER NOT NULL REFERENCES titles(tmdb_id) ON DELETE CASCADE,
    status TEXT NOT NULL CHECK (status IN ('plan_to_watch', 'watching', 'completed', 'dropped')),
    added_at TEXT NOT NULL DEFAULT (datetime('now')),
    PRIMARY KEY (user_id, tmdb_id)
);

-- Progress table (episode-level playback position)
CREATE TABLE progress (
    user_id TEXT NOT NULL REFERENCES users(id) ON DELETE CASCADE,
    tmdb_id INTEGER NOT NULL REFERENCES titles(tmdb_id) ON DELETE CASCADE,
    season INTEGER,
    episode INTEGER,
    position_sec INTEGER NOT NULL DEFAULT 0,
    duration_sec INTEGER,
    updated_at TEXT NOT NULL DEFAULT (datetime('now')),
    PRIMARY KEY (user_id, tmdb_id, season, episode)
);

-- Ratings table (1-10 score)
CREATE TABLE ratings (
    user_id TEXT NOT NULL REFERENCES users(id) ON DELETE CASCADE,
    tmdb_id INTEGER NOT NULL REFERENCES titles(tmdb_id) ON DELETE CASCADE,
    score INTEGER NOT NULL CHECK (score BETWEEN 1 AND 10),
    rated_at TEXT NOT NULL DEFAULT (datetime('now')),
    PRIMARY KEY (user_id, tmdb_id)
);

-- Source preferences per user/content type
CREATE TABLE source_prefs (
    user_id TEXT NOT NULL REFERENCES users(id) ON DELETE CASCADE,
    content_type TEXT NOT NULL CHECK (content_type IN ('movie', 'series')),
    ordered_sources TEXT NOT NULL DEFAULT '[]', -- JSON array of provider names
    PRIMARY KEY (user_id, content_type)
);

-- Source health tracking
CREATE TABLE source_health (
    provider TEXT PRIMARY KEY,
    success_count INTEGER NOT NULL DEFAULT 0,
    fail_count INTEGER NOT NULL DEFAULT 0,
    avg_latency_ms INTEGER NOT NULL DEFAULT 0,
    last_checked TEXT
);

-- Indexes for common queries
CREATE INDEX idx_titles_title ON titles(title);
CREATE INDEX idx_titles_kind ON titles(kind);
CREATE INDEX idx_watchlist_user ON watchlist(user_id);
CREATE INDEX idx_progress_user ON progress(user_id);
CREATE INDEX idx_ratings_user ON ratings(user_id);
CREATE INDEX idx_profiles_user ON profiles(user_id);
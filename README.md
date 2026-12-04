<div align="center">
  <h1>By Any Streamz (BAS)</h1>
  <p><strong>🎬 A multi-source streaming aggregator with Trakt sync, mood-based recommendations, and 1-5★ ratings</strong></p>
  
  <p>
    <a href="https://github.com/BlancoBAM/By-Any-Streamz/actions/workflows/ci.yml"><img src="https://github.com/BlancoBAM/By-Any-Streamz/actions/workflows/ci.yml/badge.svg" alt="CI"></a>
    <a href="https://crates.io/crates/bas-common"><img src="https://img.shields.io/crates/v/bas-common?label=bas-common" alt="bas-common"></a>
    <a href="https://crates.io/crates/bas-core"><img src="https://img.shields.io/crates/v/bas-core?label=bas-core" alt="bas-core"></a>
    <a href="https://crates.io/crates/bas-server"><img src="https://img.shields.io/crates/v/bas-server?label=bas-server" alt="bas-server"></a>
    <a href="https://crates.io/crates/bas-web"><img src="https://img.shields.io/crates/v/bas-web?label=bas-web" alt="bas-web"></a>
    <a href="https://docs.rs/bas-common"><img src="https://img.shields.io/docsrs/bas-common" alt="docs.rs bas-common"></a>
    <a href="https://docs.rs/bas-core"><img src="https://img.shields.io/docsrs/bas-core" alt="docs.rs bas-core"></a>
    <a href="https://docs.rs/bas-server"><img src="https://img.shields.io/docsrs/bas-server" alt="docs.rs bas-server"></a>
    <a href="https://docs.rs/bas-web"><img src="https://img.shields.io/docsrs/bas-web" alt="docs.rs bas-web"></a>
    <a href="https://github.com/BlancoBAM/By-Any-Streamz/blob/main/LICENSE"><img src="https://img.shields.io/github/license/BlancoBAM/By-Any-Streamz" alt="License"></a>
    <a href="https://rust-lang.org"><img src="https://img.shields.io/badge/rust-1.100%2B-orange" alt="Rust"></a>
    <a href="https://github.com/BlancoBAM/By-Any-Streamz"><img src="https://img.shields.io/badge/status-WIP%20(Work%20In%20Progress)-yellow" alt="WIP"></a>
  </p>
</div>

---

## 📖 Overview

**By Any Streamz (BAS)** is a modern, self-hosted streaming aggregator built in Rust. It aggregates content from multiple streaming providers with automatic failover, provides Trakt.tv synchronization, mood/genre-based recommendations, 1-5 star ratings, watchlists, and continue-watching progress tracking — all in a single binary deployment.

> ⚠️ **WIP (Work In Progress)** — This project is under active development. APIs, database schemas, and features may change without notice. Not recommended for production use yet.

---

## 🏗 Architecture

```
┌─────────────────────────────────────────────────────────────────┐
│                        bas-server (Axum)                         │
│  ┌─────────────┐  ┌─────────────┐  ┌─────────────┐              │
│  │   REST API  │  │  Auth/JWT   │  │  TMDB Client│              │
│  └──────┬──────┘  └──────┬──────┘  └──────┬──────┘              │
│         │                │                │                      │
│         ▼                ▼                ▼                      │
│  ┌─────────────────────────────────────────────────────────┐    │
│  │              bas-core: SourceResolver                    │    │
│  │  ┌─────────┐ ┌─────────┐ ┌─────────┐ ┌─────────┐        │    │
│  │  │Provider │ │Provider │ │Provider │ │Provider │ ...    │    │
│  │  └────┬────┘ └────┬────┘ └────┬────┘ └────┬────┘        │    │
│  └───────┼────────────┼────────────┼────────────┼───────────┘    │
│          │            │            │            │                │
│          ▼            ▼            ▼            ▼                │
│    ┌──────────┐ ┌──────────┐ ┌──────────┐ ┌──────────┐          │
│    │vidsrc.sh │ │screensc..│ │vsembed.su│ │proton... │          │
│    └──────────┘ └──────────┘ └──────────┘ └──────────┘          │
└─────────────────────────────────────────────────────────────────┘
                              │
                              ▼
┌─────────────────────────────────────────────────────────────────┐
│                        bas-web (Leptos/WASM)                     │
│  ┌──────────┐ ┌──────────┐ ┌──────────┐ ┌──────────┐           │
│  │  Home    │ │ Movies   │ │ TV Shows │ │ Search   │           │
│  └──────────┘ └──────────┘ └──────────┘ └──────────┘           │
│  ┌──────────┐ ┌──────────┐ ┌──────────┐ ┌──────────┐           │
│  │ Watchlist│ │ Continue │ │Recommend │ │ Settings │           │
│  └──────────┘ └──────────┘ └──────────┘ └──────────┘           │
└─────────────────────────────────────────────────────────────────┘
```

### Crate Structure

| Crate | Purpose | Version |
|-------|---------|---------|
| [`bas-common`](https://crates.io/crates/bas-common) | Shared types, serialization, Trakt models, Mood enum, Rating (1-5) | `0.1.0-alpha.1` |
| [`bas-core`](https://crates.io/crates/bas-core) | Domain models, Provider trait, SourceResolver with failover & health tracking | `0.1.0-alpha.1` |
| [`bas-server`](https://crates.io/crates/bas-server) | Axum REST API, Auth (JWT), TMDB integration, SQLite persistence, Trakt sync | `0.1.0-alpha.1` |
| [`bas-web`](https://crates.io/crates/bas-web) | Leptos CSR frontend, WASM, HLS.js video player, responsive UI | `0.1.0-alpha.1` |

All crates are published under the **BAS** namespace (`bas-*`) for clear ownership and discoverability on crates.io.

---

## ✨ Features

### 🎯 Core Streaming
- **Multi-provider aggregation** — 25+ streaming sources with automatic failover
- **Health-aware resolver** — Tracks latency, success/failure rates, skips unhealthy providers after 5 failures
- **User-configurable priority** — Drag-and-drop source reordering per content type (movie/series)
- **HLS.js video player** — Quality/subtitle/audio selection, playback speed, keyboard shortcuts, fullscreen, mobile responsive

### 🔐 Authentication & Sync
- **JWT-based auth** — Register, login, logout, HttpOnly cookies
- **Trakt.tv OAuth** — Device code flow, bidirectional sync (watchlist, ratings, progress, history)
- **Multi-profile support** — Household profiles with parental PIN

### ⭐ Personalization
- **1-5 star ratings** — Half-star precision, per-title/episode
- **Watchlist** — Plan to Watch / Watching / Completed / Dropped / On Hold
- **Continue Watching** — Per-episode progress with resume position, season/episode badges
- **Mood-based recommendations** — Chill, Hype, Scary, Feel-Good, Thoughtful, Nostalgic
- **Genre-based recommendations** — Learned from your ratings
- **General recommendations** — Hybrid collaborative + content-based
- **Mood preference persistence** — Server-stored per user

### 🎨 Frontend (Leptos + WASM)
- **Spotlight hero** — Featured content with backdrop art
- **Infinite scroll grids** — Skeleton loaders, genre pills, sort dropdown
- **Detail pages** — Full TMDB metadata, seasons/episodes for TV, play button
- **Settings** — Theme/accent selectors, source management with health stats, Trakt sync, mood picker, logout
- **Bottom navigation** — Home, Movies, TV, Search, Watchlist, Recommendations, Settings

---

## 🚀 Quick Start

### Prerequisites
- **Rust 1.100+** (stable)
- **Node.js 20+** (for WASM build tooling)
- **TMDB API Key** — Get one at [themoviedb.org](https://www.themoviedb.org/settings/api)
- **Trakt.tv App** (optional) — For sync features, create at [trakt.tv/oauth/applications](https://trakt.tv/oauth/applications)

### Environment Variables
```bash
export TMDB_API_KEY="your_tmdb_api_key"
export TRAKT_CLIENT_ID="your_trakt_client_id"
export TRAKT_CLIENT_SECRET="your_trakt_client_secret"
export TRAKT_REDIRECT_URI="http://localhost:3000/auth/trakt/callback"
# Optional: DATABASE_URL="sqlite:data/bas.sqlite" (default)
```

### Build & Run (Development)
```bash
# Clone
git clone https://github.com/BlancoBAM/By-Any-Streamz.git
cd By-Any-Streamz

# Install WASM target
rustup target add wasm32-unknown-unknown

# Build all crates (includes WASM frontend)
cargo build --release --workspace

# Run server (serves API + static WASM assets)
TMDB_API_KEY="your_key" ./target/release/bas-server

# Open http://localhost:3000
```

### Production Deployment (Single Binary)
```bash
# Build optimized release
cargo build --release --workspace

# The binary at ./target/release/bas-server is self-contained:
# - Serves REST API on /api/*
# - Serves WASM frontend (pkg/*.wasm, pkg/*.js) on /
# - SPA fallback to index.html for client-side routing
# - SQLite database at ./data/bas.sqlite

# Run with systemd, Docker, or directly:
TMDB_API_KEY="..." TRAKT_CLIENT_ID="..." TRAKT_CLIENT_SECRET="..." \
  ./target/release/bas-server
```

---

## 📚 API Reference

### Public Endpoints
| Method | Path | Description |
|--------|------|-------------|
| `GET` | `/api/health` | Health check |
| `GET` | `/api/search?q={query}` | TMDB multi-search |
| `GET` | `/api/trending` | Trending movies & TV |
| `GET` | `/api/genres` | Genre list (movie & TV) |
| `GET` | `/api/movies` | Paginated movie list (filters: genre, sort, page) |
| `GET` | `/api/tv` | Paginated TV list (filters: genre, sort, page) |
| `GET` | `/api/title/{tmdb_id}` | Full title details + seasons |
| `GET` | `/api/sources` | Provider health stats |
| `POST` | `/api/auth/register` | Register new user |
| `POST` | `/api/auth/login` | Login (returns JWT cookie) |

### Protected Endpoints (require `Authorization: Bearer <token>` or HttpOnly cookie)
| Method | Path | Description |
|--------|------|-------------|
| `GET` | `/api/watchlist` | Get user watchlist |
| `POST` | `/api/watchlist` | Add to watchlist |
| `DELETE` | `/api/watchlist/{tmdb_id}` | Remove from watchlist |
| `GET` | `/api/progress/all` | All progress entries |
| `GET` | `/api/progress/{tmdb_id}` | Progress for title |
| `POST` | `/api/progress` | Update progress (position, duration, season, episode) |
| `GET` | `/api/rating/{tmdb_id}` | Get user rating |
| `POST` | `/api/rating` | Set rating (1-5 stars) |
| `GET` | `/api/recommendations/mood` | Mood-based recs (query: `mood`) |
| `GET` | `/api/recommendations/genre` | Genre-based recs |
| `GET` | `/api/recommendations/general` | General hybrid recs |
| `GET` | `/api/recommendations/continue` | Continue watching |
| `POST` | `/api/trakt/auth` | Initiate Trakt device code flow |
| `POST` | `/api/trakt/sync` | Trigger full Trakt sync |
| `GET` | `/api/mood` | Get user mood preference |
| `POST` | `/api/mood` | Set user mood preference |
| `POST` | `/api/auth/logout` | Logout |
| `GET` | `/api/sources/{tmdb_id}` | Resolve stream URL (with failover) |
| `POST` | `/api/sources/reorder` | Reorder source priority |

---

## 🛠 Development

### Project Structure
```
By-Any-Streamz/
├── Cargo.toml                 # Workspace root
├── README.md                  # This file
├── LICENSE                    # MIT OR Apache-2.0
├── .github/
│   └── workflows/
│       └── ci.yml             # CI/CD pipeline
├── crates/
│   ├── bas-common/            # Shared types
│   │   ├── Cargo.toml
│   │   └── src/lib.rs
│   ├── bas-core/              # Domain & providers
│   │   ├── Cargo.toml
│   │   └── src/
│   │       ├── lib.rs
│   │       └── providers.rs
│   ├── bas-server/            # Axum backend
│   │   ├── Cargo.toml
│   │   ├── src/
│   │   │   ├── main.rs
│   │   │   ├── api.rs
│   │   │   ├── auth.rs
│   │   │   ├── db.rs
│   │   │   └── tmdb.rs
│   │   └── migrations/        # SQLx migrations
│   └── bas-web/               # Leptos frontend
│       ├── Cargo.toml
│       ├── src/
│       │   ├── main.rs
│       │   ├── lib.rs
│       │   ├── api.rs
│       │   ├── types.rs
│       │   ├── wasm/
│       │   │   ├── hls_bindings.rs
│       │   │   └── hls_stub.rs
│       │   ├── components/
│       │   └── pages/
│       └── index.html
```

### Commands
```bash
# Check all crates
cargo check --workspace

# Run tests
cargo test --workspace

# Format code
cargo fmt --all

# Lint
cargo clippy --workspace -- -D warnings

# Build WASM only
cargo build --target wasm32-unknown-unknown --release -p bas-web

# Generate docs
cargo doc --workspace --no-deps --open
```

### Database Migrations
Migrations are in `crates/bas-server/migrations/` and run automatically on startup via SQLx.

---

## 📦 Publishing to crates.io

Each crate is independently publishable:

```bash
# From workspace root
cargo publish -p bas-common
cargo publish -p bas-core
cargo publish -p bas-server
cargo publish -p bas-web
```

Crates use **pre-release versioning** (`0.1.0-alpha.1`) per [SemVer](https://semver.org/) for early development. Stable `1.0.0` will follow API stabilization.

---

## 🔗 Links

- **Repository**: https://github.com/BlancoBAM/By-Any-Streamz
- **Issues**: https://github.com/BlancoBAM/By-Any-Streamz/issues
- **Documentation**: https://docs.rs/bas-common (and bas-core, bas-server, bas-web)
- **crates.io**: [bas-common](https://crates.io/crates/bas-common) · [bas-core](https://crates.io/crates/bas-core) · [bas-server](https://crates.io/crates/bas-server) · [bas-web](https://crates.io/crates/bas-web)

---

## 📄 License

Licensed under either of:
- MIT license ([LICENSE-MIT](LICENSE-MIT) or http://opensource.org/licenses/MIT)
- Apache License, Version 2.0 ([LICENSE-APACHE](LICENSE-APACHE) or http://www.apache.org/licenses/LICENSE-2.0)

at your option.

---

## 👤 Author

**BlancoBAM** — [GitHub](https://github.com/BlancoBAM) · [Trakt](https://trakt.tv/users/blancobam)

---

<div align="center">
  <sub>Built with ❤️ in Rust • <a href="https://github.com/BlancoBAM/By-Any-Streamz">By Any Streamz</a> • WIP (Work In Progress)</sub>
</div>
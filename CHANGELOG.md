# Changelog

All notable changes to By Any Streamz (BAS) will be documented in this file.

The format is based on [Keep a Changelog](https://keepachangelog.com/en/1.0.0/),
and this project adheres to [Semantic Versioning](https://semver.org/spec/v2.0.0.html).

> ⚠️ **WIP (Work In Progress)** — This project uses pre-release versioning (`0.x.y-alpha.z`). APIs, database schemas, and features may change without notice.

## [Unreleased]

### Added
- Initial project structure with 4 crates: `bas-common`, `bas-core`, `bas-server`, `bas-web`
- Multi-provider streaming aggregation with 25+ sources
- SourceResolver with automatic failover and health tracking
- TMDB integration for metadata (search, trending, genres, discover, details)
- Axum REST API with JWT authentication
- Trakt.tv OAuth device code flow and bidirectional sync
- Leptos CSR frontend with WASM compilation
- HLS.js video player with quality/subtitle/audio/speed controls
- 1-5 star rating system with half-star precision
- Watchlist with statuses (Plan to Watch, Watching, Completed, Dropped, On Hold)
- Continue Watching with per-episode progress tracking
- Mood-based recommendations (Chill, Hype, Scary, Feel-Good, Thoughtful, Nostalgic)
- Genre-based and general hybrid recommendations
- Theme/accent customization
- User-configurable source priority with drag-and-drop reordering
- Source health dashboard in settings
- Responsive mobile-first UI with bottom navigation
- Comprehensive documentation and GitHub Actions CI/CD

### Changed
- Renamed crates from `byany-*` to `bas-*` namespace
- Renamed project from "BamWood" to "By Any Streamz (BAS)"
- Database file renamed from `bamwood.sqlite` to `bas.sqlite`
- Session cookie renamed from `bamwood_session` to `bas_session`
- All internal references updated to "By Any Streamz"

### Fixed
- WASM HLS.js bindings rewritten using `js_sys::Reflect` for stable Rust 1.100.1 compatibility
- Frontend closure capture/move semantics in new pages
- Lifetime issues in recommendation and continue-watching components

## [0.1.0-alpha.1] - 2024-12-04

### Added
- Initial pre-release with all core features implemented
- Pre-release versioning scheme established
- GitHub Actions workflow for CI, docs, and pre-release publishing
- Dual MIT/Apache-2.0 licensing
- Comprehensive README with architecture diagram, API reference, and deployment guide

---

## Versioning Scheme

This project follows [SemVer](https://semver.org/) with pre-release identifiers:

- `0.1.0-alpha.1` — Alpha releases (early development, breaking changes expected)
- `0.1.0-beta.1` — Beta releases (feature complete, testing phase)
- `0.1.0-rc.1` — Release candidates (stable, final testing)
- `1.0.0` — First stable release (API frozen)

Pre-releases are published to crates.io with the `-alpha`, `-beta`, `-rc` suffixes.
Stable releases will be published without suffix.

## Links

- [Repository](https://github.com/BlancoBAM/By-Any-Streamz)
- [Releases](https://github.com/BlancoBAM/By-Any-Streamz/releases)
- [Issues](https://github.com/BlancoBAM/By-Any-Streamz/issues)
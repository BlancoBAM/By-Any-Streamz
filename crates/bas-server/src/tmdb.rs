use reqwest::Client;
use serde::{Deserialize, Serialize};
use std::sync::Arc;
use tracing::{debug, warn};

#[derive(Debug, Clone)]
pub struct TmdbClient {
    client: Client,
    api_key: String,
    base_url: String,
    image_base_url: String,
}

impl TmdbClient {
    pub fn new(api_key: String) -> Self {
        Self {
            client: Client::new(),
            api_key,
            base_url: "https://api.themoviedb.org/3".to_string(),
            image_base_url: "https://image.tmdb.org/t/p".to_string(),
        }
    }

    pub fn image_url(&self, size: &str, path: &str) -> String {
        format!("{}/{}{}", self.image_base_url, size, path)
    }

    async fn get<T: for<'de> Deserialize<'de>>(
        &self,
        endpoint: &str,
        params: &[(&str, &str)],
    ) -> Result<T, String> {
        let mut query = vec![("api_key", self.api_key.as_str())];
        query.extend(params.iter().map(|(k, v)| (*k, *v)));

        let url = format!("{}{}", self.base_url, endpoint);
        debug!("TMDB request: {}", url);

        let resp = self
            .client
            .get(&url)
            .query(&query)
            .send()
            .await
            .map_err(|e| format!("TMDB request failed: {}", e))?;

        if !resp.status().is_success() {
            let status = resp.status();
            let text = resp.text().await.unwrap_or_default();
            warn!("TMDB error {}: {}", status, text);
            return Err(format!("TMDB API error: {}", status));
        }

        resp.json()
            .await
            .map_err(|e| format!("TMDB parse error: {}", e))
    }

    pub async fn search_multi(&self, query: &str, page: u32) -> Result<TmdbSearchResponse, String> {
        self.get(
            "/search/multi",
            &[
                ("query", query),
                ("page", &page.to_string()),
                ("include_adult", "false"),
                ("language", "en-US"),
            ],
        )
        .await
    }

    pub async fn trending(
        &self,
        media_type: &str,
        time_window: &str,
        page: u32,
    ) -> Result<TmdbSearchResponse, String> {
        self.get(
            &format!("/trending/{}/{}", media_type, time_window),
            &[("page", &page.to_string())],
        )
        .await
    }

    pub async fn discover_movies(
        &self,
        params: &[(&str, &str)],
    ) -> Result<TmdbSearchResponse, String> {
        self.get("/discover/movie", params).await
    }

    pub async fn discover_tv(&self, params: &[(&str, &str)]) -> Result<TmdbSearchResponse, String> {
        self.get("/discover/tv", params).await
    }

    pub async fn movie_details(&self, id: u32) -> Result<TmdbMovieDetail, String> {
        self.get(
            &format!("/movie/{}", id),
            &[
                ("append_to_response", "credits,videos,images,external_ids"),
                ("language", "en-US"),
            ],
        )
        .await
    }

    pub async fn tv_details(&self, id: u32) -> Result<TmdbTvDetail, String> {
        self.get(
            &format!("/tv/{}", id),
            &[
                ("append_to_response", "credits,videos,images,external_ids"),
                ("language", "en-US"),
            ],
        )
        .await
    }

    pub async fn tv_season_details(
        &self,
        id: u32,
        season: u32,
    ) -> Result<TmdbSeasonDetail, String> {
        self.get(
            &format!("/tv/{}/season/{}", id, season),
            &[("language", "en-US")],
        )
        .await
    }

    pub async fn genres_movie(&self) -> Result<TmdbGenresResponse, String> {
        self.get("/genre/movie/list", &[("language", "en-US")])
            .await
    }

    pub async fn genres_tv(&self) -> Result<TmdbGenresResponse, String> {
        self.get("/genre/tv/list", &[("language", "en-US")]).await
    }
}

#[derive(Debug, Deserialize, Serialize)]
pub struct TmdbSearchResponse {
    pub page: u32,
    pub results: Vec<TmdbSearchResult>,
    pub total_pages: u32,
    pub total_results: u32,
}

#[derive(Debug, Deserialize, Serialize)]
pub struct TmdbSearchResult {
    pub id: u32,
    pub media_type: Option<String>,
    pub title: Option<String>,
    pub name: Option<String>,
    pub overview: Option<String>,
    pub poster_path: Option<String>,
    pub backdrop_path: Option<String>,
    pub release_date: Option<String>,
    pub first_air_date: Option<String>,
    pub vote_average: Option<f32>,
    pub vote_count: Option<u32>,
    pub genre_ids: Vec<u32>,
    pub adult: bool,
    pub original_language: String,
    pub popularity: f32,
}

#[derive(Debug, Deserialize, Serialize)]
pub struct TmdbMovieDetail {
    pub id: u32,
    pub title: String,
    pub overview: Option<String>,
    pub poster_path: Option<String>,
    pub backdrop_path: Option<String>,
    pub release_date: Option<String>,
    pub vote_average: Option<f32>,
    pub vote_count: Option<u32>,
    pub runtime: Option<u32>,
    pub genres: Vec<TmdbGenre>,
    pub imdb_id: Option<String>,
    pub external_ids: Option<TmdbExternalIds>,
}

#[derive(Debug, Deserialize, Serialize)]
pub struct TmdbTvDetail {
    pub id: u32,
    pub name: String,
    pub overview: Option<String>,
    pub poster_path: Option<String>,
    pub backdrop_path: Option<String>,
    pub first_air_date: Option<String>,
    pub vote_average: Option<f32>,
    pub vote_count: Option<u32>,
    pub number_of_seasons: u32,
    pub number_of_episodes: u32,
    pub genres: Vec<TmdbGenre>,
    pub seasons: Vec<TmdbSeason>,
    pub imdb_id: Option<String>,
    pub external_ids: Option<TmdbExternalIds>,
}

#[derive(Debug, Deserialize, Serialize)]
pub struct TmdbSeasonDetail {
    pub id: u32,
    pub season_number: u32,
    pub name: Option<String>,
    pub overview: Option<String>,
    pub air_date: Option<String>,
    pub episodes: Vec<TmdbEpisode>,
}

#[derive(Debug, Deserialize, Serialize)]
pub struct TmdbEpisode {
    pub id: u32,
    pub episode_number: u32,
    pub season_number: u32,
    pub name: Option<String>,
    pub overview: Option<String>,
    pub still_path: Option<String>,
    pub air_date: Option<String>,
    pub vote_average: Option<f32>,
    pub vote_count: Option<u32>,
    pub runtime: Option<u32>,
}

#[derive(Debug, Deserialize, Serialize)]
pub struct TmdbSeason {
    pub id: u32,
    pub season_number: u32,
    pub name: Option<String>,
    pub overview: Option<String>,
    pub poster_path: Option<String>,
    pub air_date: Option<String>,
    pub episode_count: u32,
}

#[derive(Debug, Deserialize, Serialize)]
pub struct TmdbGenre {
    pub id: u32,
    pub name: String,
}

#[derive(Debug, Deserialize, Serialize)]
pub struct TmdbGenresResponse {
    pub genres: Vec<TmdbGenre>,
}

#[derive(Debug, Deserialize, Serialize)]
pub struct TmdbExternalIds {
    pub imdb_id: Option<String>,
    pub facebook_id: Option<String>,
    pub instagram_id: Option<String>,
    pub twitter_id: Option<String>,
}

impl From<&TmdbSearchResult> for bas_common::Title {
    fn from(r: &TmdbSearchResult) -> Self {
        let kind = match r.media_type.as_deref() {
            Some("tv") => bas_common::TitleKind::Series,
            Some("movie") => bas_common::TitleKind::Movie,
            _ => bas_common::TitleKind::Movie,
        };

        let title = r.title.clone().or(r.name.clone()).unwrap_or_default();
        let release_year = r
            .release_date
            .clone()
            .or(r.first_air_date.clone())
            .map(|d| d.split('-').next().and_then(|y| y.parse::<u16>().ok()))
            .flatten();

        Self {
            tmdb_id: r.id,
            kind,
            title,
            overview: r.overview.clone(),
            poster_path: r.poster_path.clone(),
            backdrop_path: r.backdrop_path.clone(),
            release_year,
            rating: r.vote_average,
            vote_count: r.vote_count,
            runtime: None,
            genres: Vec::new(),
            imdb_id: None,
        }
    }
}

impl From<&TmdbMovieDetail> for bas_common::Title {
    fn from(d: &TmdbMovieDetail) -> Self {
        Self {
            tmdb_id: d.id,
            kind: bas_common::TitleKind::Movie,
            title: d.title.clone(),
            overview: d.overview.clone(),
            poster_path: d.poster_path.clone(),
            backdrop_path: d.backdrop_path.clone(),
            release_year: d
                .release_date
                .as_ref()
                .and_then(|date| date.split('-').next().and_then(|y| y.parse().ok())),
            rating: d.vote_average,
            vote_count: d.vote_count,
            runtime: d.runtime,
            genres: d.genres.iter().map(|g| g.name.clone()).collect(),
            imdb_id: d.imdb_id.clone(),
        }
    }
}

impl From<&TmdbTvDetail> for bas_common::Title {
    fn from(d: &TmdbTvDetail) -> Self {
        Self {
            tmdb_id: d.id,
            kind: bas_common::TitleKind::Series,
            title: d.name.clone(),
            overview: d.overview.clone(),
            poster_path: d.poster_path.clone(),
            backdrop_path: d.backdrop_path.clone(),
            release_year: d
                .first_air_date
                .as_ref()
                .and_then(|date| date.split('-').next().and_then(|y| y.parse().ok())),
            rating: d.vote_average,
            vote_count: d.vote_count,
            runtime: d
                .seasons
                .first()
                .and_then(|s| s.episode_count.checked_mul(30)), // rough estimate
            genres: d.genres.iter().map(|g| g.name.clone()).collect(),
            imdb_id: d.imdb_id.clone(),
        }
    }
}

pub type SharedTmdbClient = Arc<TmdbClient>;

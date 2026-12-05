use crate::api::{fetch_continue_watching, fetch_trending};
use crate::types::{
    RecommendationResponse, SearchResult, backdrop_url, detail_href, format_rating, kind_label,
    poster_url,
};
use crate::ui::{Button, CoverflowItem, GlassyCoverflow, MovieCard, Rail, SkeletonGrid};
use leptos::*;

/// How many titles the hero coverflow shows (movies and series interleaved).
const HERO_COUNT: usize = 10;

fn to_coverflow(r: &SearchResult) -> CoverflowItem {
    let mut subtitle = vec![];
    if let Some(y) = r.release_year {
        subtitle.push(y.to_string());
    }
    subtitle.push(kind_label(&r.kind).to_string());
    let mut badges = vec![];
    if r.rating.is_some() {
        badges.push(format!("★ {}", format_rating(r.rating)));
    }
    badges.extend(subtitle.iter().cloned());
    CoverflowItem {
        id: format!("{}-{}", r.kind, r.tmdb_id),
        title: r.title.clone(),
        subtitle: subtitle.join(" · "),
        image: poster_url(r.poster_path.as_deref(), "w500"),
        backdrop: r.backdrop_path.as_deref().map(|p| backdrop_url(Some(p))),
        description: r.overview.clone(),
        href: Some(detail_href(&r.kind, r.tmdb_id)),
        badges,
    }
}

fn interleave(a: &[SearchResult], b: &[SearchResult], n: usize) -> Vec<SearchResult> {
    let mut out = Vec::with_capacity(n);
    let (mut ai, mut bi) = (a.iter(), b.iter());
    while out.len() < n {
        let (x, y) = (ai.next(), bi.next());
        if x.is_none() && y.is_none() {
            break;
        }
        out.extend(x.cloned());
        if out.len() < n {
            out.extend(y.cloned());
        }
    }
    out
}

fn continue_to_card(r: RecommendationResponse) -> (SearchResult, Option<f32>) {
    let progress = r.progress.as_ref().map(|p| p.progress_percent);
    (
        SearchResult {
            tmdb_id: r.tmdb_id,
            kind: r.kind,
            title: r.title,
            poster_path: r.poster_path,
            backdrop_path: r.backdrop_path,
            overview: r.overview,
            release_year: r.release_year,
            rating: r.rating,
        },
        progress,
    )
}

#[component]
pub fn Home() -> impl IntoView {
    let (movies, set_movies) = create_signal::<Vec<SearchResult>>(Vec::new());
    let (shows, set_shows) = create_signal::<Vec<SearchResult>>(Vec::new());
    let (resume, set_resume) = create_signal::<Vec<(SearchResult, Option<f32>)>>(Vec::new());
    let (loading, set_loading) = create_signal(true);
    let (error, set_error) = create_signal::<Option<String>>(None);

    let load_data = move || {
        set_loading.set(true);
        set_error.set(None);
        spawn_local(async move {
            match fetch_trending().await {
                Ok(t) => {
                    set_movies.set(t.movies);
                    set_shows.set(t.tv);
                }
                Err(e) => set_error.set(Some(e)),
            }
            set_loading.set(false);
        });
        // Signed-out users get a 401 here; the rail simply stays hidden.
        spawn_local(async move {
            if let Ok(list) = fetch_continue_watching().await {
                set_resume.set(list.into_iter().map(continue_to_card).collect());
            }
        });
    };

    load_data();

    let hero_items = Signal::derive(move || {
        movies
            .with(|m| shows.with(|s| interleave(m, s, HERO_COUNT)))
            .iter()
            .map(to_coverflow)
            .collect::<Vec<_>>()
    });

    view! {
        <div class="home">
            <Show when=move || loading.get()>
                <div class="gc-skeleton" aria-hidden="true">
                    <div class="gc-skeleton-card"></div>
                    <div class="gc-skeleton-card"></div>
                    <div class="gc-skeleton-card"></div>
                </div>
                <SkeletonGrid count=6 />
            </Show>

            <Show when=move || error.get().is_some() && !loading.get()>
                <div class="error-state">
                    <h3>"Unable to load trending"</h3>
                    <p>{move || error.get().unwrap_or_default()}</p>
                    <Button class="btn btn-primary" on_click=Callback::new(move |_| load_data())>
                        "Retry"
                    </Button>
                </div>
            </Show>

            <Show when=move || !loading.get() && error.get().is_none()>
                <GlassyCoverflow
                    items=hero_items
                    initial_index=0
                    auto_play=true
                    label="Trending this week"
                />

                <div class="home-rails">
                    <Show when=move || !resume.with(|r| r.is_empty())>
                        <Rail title="Continue Watching" subtitle="Pick up where you left off">
                            {move || resume.get().into_iter().map(|(m, p)| match p {
                                Some(p) => view! { <MovieCard movie=m progress=p /> },
                                None => view! { <MovieCard movie=m /> },
                            }).collect_view()}
                        </Rail>
                    </Show>

                    <Show when=move || !movies.with(|m| m.is_empty())>
                        <Rail title="Trending Movies" subtitle="This week on TMDB">
                            {move || movies.get().into_iter().map(|m| view! { <MovieCard movie=m /> }).collect_view()}
                        </Rail>
                    </Show>

                    <Show when=move || !shows.with(|s| s.is_empty())>
                        <Rail title="Trending Series" subtitle="This week on TMDB">
                            {move || shows.get().into_iter().map(|m| view! { <MovieCard movie=m /> }).collect_view()}
                        </Rail>
                    </Show>

                    <Show when=move || movies.with(|m| m.is_empty()) && shows.with(|s| s.is_empty())>
                        <div class="empty-state">
                            <h3>"No trending content"</h3>
                            <p>"Check that TMDB_API_KEY is set on the server."</p>
                        </div>
                    </Show>
                </div>
            </Show>
        </div>
    }
}

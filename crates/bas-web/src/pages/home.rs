use crate::ThemeState;
use crate::api::fetch_trending;
use crate::types::SearchResult;
use crate::ui::*;
use leptos::*;
use leptos_router::*;

#[component]
pub fn Home() -> impl IntoView {
    let theme = use_context::<ThemeState>().expect("theme context");
    let (movies, set_movies) = create_signal::<Vec<SearchResult>>(Vec::new());
    let (loading, set_loading) = create_signal(true);
    let (error, set_error) = create_signal::<Option<String>>(None);

    let load_data = move |_| {
        set_loading.set(true);
        set_error.set(None);
        spawn_local(async move {
            match fetch_trending().await {
                Ok(t) => set_movies.set(t.movies),
                Err(e) => set_error.set(Some(e)),
            }
            set_loading.set(false);
        });
    };

    create_effect(move |_| {
        load_data(());
    });

    let movie_list = move || {
        movies
            .get()
            .into_iter()
            .map(|m| {
                let poster_path = m.poster_path.clone().unwrap_or_default();
                let poster = if poster_path.is_empty() {
                    crate::types::poster_url(None, "w500")
                } else {
                    crate::types::poster_url(Some(&poster_path), "w500")
                };
                let rating = m
                    .rating
                    .map(|r| format!("{:.1}", r))
                    .unwrap_or_else(|| "N/A".to_string());
                let year = m.release_year.map(|y| y.to_string()).unwrap_or_default();
                view! {
                    <div class="movie-card">
                        <div class="movie-poster">
                            <img src=poster alt=format!("{} poster", m.title) />
                            <div class="movie-kind-badge">{m.kind}</div>
                            <div class="movie-rating-badge">{rating}</div>
                        </div>
                        <div class="movie-info">
                            <div class="movie-title">{m.title}</div>
                            <div class="movie-year">{year}</div>
                        </div>
                    </div>
                }
            })
            .collect::<Vec<_>>()
    };

    view! {
        <div class="app-main">
            <section class="section-header">
                <h2>"Trending Now"</h2>
                <div class="hero-meta">
                    <span>"Updated today"</span>
                </div>
            </section>

            <Show when=move || loading.get()>
                <SkeletonGrid count=8 />
            </Show>

            <Show when=move || error.get().is_some() && !loading.get()>
                <div class="error-state">
                    <h3>"Unable to load trending"</h3>
                    <p>{move || error.get().unwrap_or_default()}</p>
                    <Button class="btn-primary" on_click=Callback::new(move |_| load_data(()))>"Retry"</Button>
                </div>
            </Show>

            <Show when=move || !movies.get().is_empty() && !loading.get()>
                <div class="content-grid">
                    {movie_list}
                </div>
            </Show>

            <Show when=move || movies.get().is_empty() && !loading.get() && error.get().is_none()>
                <div class="empty-state">
                    <h3>"No trending content"</h3>
                </div>
            </Show>
        </div>
    }
}

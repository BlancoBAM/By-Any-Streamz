use crate::ThemeState;
use crate::api::{fetch_genres, fetch_search};
use crate::types::SearchResult;
use crate::ui::*;
use leptos::*;
use leptos_router::*;

#[component]
pub fn Search() -> impl IntoView {
    let theme = use_context::<ThemeState>().expect("theme context");
    let (query, set_query) = create_signal(String::new());
    let (results, set_results) = create_signal::<Vec<SearchResult>>(Vec::new());
    let (loading, set_loading) = create_signal(false);
    let (error, set_error) = create_signal::<Option<String>>(None);

    let on_input = move |ev: web_sys::Event| {
        let value: String = event_target_value(&ev);
        set_query.set(value);
    };

    let do_search = move || {
        let q = query.get();
        if q.is_empty() {
            set_results.set(Vec::new());
            set_error.set(None);
            return;
        }
        set_loading.set(true);
        set_error.set(None);

        spawn_local(async move {
            match fetch_search(&q).await {
                Ok(r) => {
                    set_results.set(r);
                    set_loading.set(false);
                }
                Err(e) => {
                    set_error.set(Some(e));
                    set_loading.set(false);
                }
            }
        });
    };

    let clear_search = move |_| {
        set_query.set(String::new());
        set_results.set(Vec::new());
        set_error.set(None);
    };

    let movie_list = move || {
        results
            .get()
            .into_iter()
            .map(|m| {
                let poster_path = m.poster_path.clone().unwrap_or_default();
                let poster = if poster_path.is_empty() {
                    crate::types::poster_url(None, "w500")
                } else {
                    crate::types::poster_url(Some(poster_path.as_str()), "w500")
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
            <div class="search-bar">
                <div class="search-input-wrapper">
                    <svg width="18" height="18" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round" stroke-linejoin="round" style="position:absolute;left:0.75rem;top:50%;transform:translateY(-50%);color:var(--muted);"><circle cx="11" cy="11" r="8" /><path d="m21 21-4.3-4.3" /></svg>
                    <input
                        type="search"
                        placeholder="Search movies & shows…"
                        prop:value=move || query.get()
                        on:input=on_input
                        class="search-input"
                    />
                    {move || if !query.get().is_empty() {
                        view! { <button class="search-clear" on:click=clear_search>"✕"</button> }.into_any()
                    } else {
                        view! { <div></div> }.into_any()
                    }}
                    <button class="btn-primary btn-sm" style="position:absolute;right:0.75rem;top:50%;transform:translateY(-50%);" on:click=move |_| do_search()>"Go"</button>
                </div>
            </div>

            <div class="search-results">
                <Show when=move || loading.get()>
                    <SkeletonGrid count=6 />
                </Show>
                <Show when=move || error.get().is_some() && !loading.get()>
                    <div class="error-state">
                        <h3>"Search error"</h3>
                        <p>{move || error.get().unwrap_or_default()}</p>
                        <Button class="btn-primary" on_click=Callback::new(move |_| do_search())>"Retry"</Button>
                    </div>
                </Show>
                <Show when=move || !results.get().is_empty() && !loading.get()>
                    <div class="content-grid">
                        {movie_list}
                    </div>
                </Show>
                <Show when=move || results.get().is_empty() && !loading.get() && !query.get().is_empty()>
                    <div class="empty-state">
                        <h3>"No results"</h3>
                        <p>"Try searching for a movie or show"</p>
                    </div>
                </Show>
            </div>
        </div>
    }
}

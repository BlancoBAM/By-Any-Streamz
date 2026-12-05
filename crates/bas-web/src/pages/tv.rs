use crate::ThemeState;
use crate::api::{fetch_genres, fetch_tv_list};
use crate::types::{Genre, SearchResult};
use crate::ui::*;
use leptos::*;

#[component]
pub fn Tv() -> impl IntoView {
    let _theme = use_context::<ThemeState>().expect("theme context");
    let (shows, set_shows) = create_signal::<Vec<SearchResult>>(Vec::new());
    let (genres, set_genres) = create_signal::<Vec<Genre>>(Vec::new());
    let (loading, set_loading) = create_signal(true);
    let (error, set_error) = create_signal::<Option<String>>(None);
    let (page, set_page) = create_signal(1u32);
    let (total_pages, set_total_pages) = create_signal(1u32);
    let (selected_genre, set_selected_genre) = create_signal::<Option<String>>(None);
    let (selected_sort, set_selected_sort) = create_signal("popular".to_string());

    let load_data = move |_| {
        let genre = selected_genre.get();
        let sort = selected_sort.get();
        let page_num = page.get();

        set_loading.set(true);
        set_error.set(None);
        spawn_local(async move {
            match fetch_tv_list(genre.as_deref(), Some(&sort), Some(page_num)).await {
                Ok(response) => {
                    if page_num == 1 {
                        set_shows.set(response.results);
                    } else {
                        set_shows.update(|s| s.extend(response.results));
                    }
                    set_total_pages.set(response.total_pages);
                }
                Err(e) => set_error.set(Some(e)),
            }
            set_loading.set(false);
        });
    };

    let load_genres = move |_| {
        spawn_local(async move {
            if let Ok(g) = fetch_genres().await {
                set_genres.set(g);
            }
        });
    };

    create_effect(move |_| {
        load_data(());
        load_genres(());
    });

    let on_genre_change = move |genre: Option<String>| {
        set_selected_genre.set(genre);
        set_page.set(1);
        load_data(());
    };

    let on_sort_change = move |sort: String| {
        set_selected_sort.set(sort);
        set_page.set(1);
        load_data(());
    };

    let load_more = move |_| {
        if page.get() < total_pages.get() && !loading.get() {
            set_page.update(|p| *p += 1);
            load_data(());
        }
    };

    let genre_pills = move || {
        let mut pills = vec![("All".to_string(), None)];
        pills.extend(
            genres
                .get()
                .into_iter()
                .map(|g| (g.name.clone(), Some(g.id.to_string()))),
        );

        pills
            .into_iter()
            .map(|(name, slug)| {
                let is_active = selected_genre.get() == slug;
                let slug_clone = slug.clone();
                view! {
                    <button
                        class=move || if is_active { "genre-pill active" } else { "genre-pill" }
                        on:click=move |_| on_genre_change(slug_clone.clone())
                    >
                        {name}
                    </button>
                }
            })
            .collect::<Vec<_>>()
    };

    let sort_options = vec![
        ("Popular".to_string(), "popular".to_string()),
        ("Top Rated".to_string(), "top_rated".to_string()),
        ("Newest".to_string(), "newest".to_string()),
        ("Oldest".to_string(), "oldest".to_string()),
    ];

    let show_list = move || {
        shows
            .get()
            .into_iter()
            .map(|s| {
                let poster_path = s.poster_path.clone().unwrap_or_default();
                let poster = if poster_path.is_empty() {
                    crate::types::poster_url(None, "w500")
                } else {
                    crate::types::poster_url(Some(&poster_path), "w500")
                };
                let rating = s
                    .rating
                    .map(|r| format!("{:.1}", r))
                    .unwrap_or_else(|| "N/A".to_string());
                let year = s.release_year.map(|y| y.to_string()).unwrap_or_default();
                view! {
                    <div class="movie-card">
                        <div class="movie-poster">
                            <img src=poster alt=format!("{} poster", s.title) loading="lazy" />
                            <div class="movie-kind-badge">{s.kind}</div>
                            <div class="movie-rating-badge">{rating}</div>
                        </div>
                        <div class="movie-info">
                            <div class="movie-title">{s.title}</div>
                            <div class="movie-year">{year}</div>
                        </div>
                    </div>
                }
            })
            .collect::<Vec<_>>()
    };

    view! {
        <div class="app-main">
            <header class="page-header">
                <h1>"TV Shows"</h1>
                <div class="page-filters">
                    <div class="genre-pills">
                        {genre_pills}
                    </div>
                    <div class="sort-select">
                        <select
                            prop:value=selected_sort
                            on:change=move |ev| {
                                let value = event_target_value(&ev);
                                on_sort_change(value);
                            }
                        >
                            {sort_options.into_iter().map(|(label, value)| {
                                view! {
                                    <option value=value>{label}</option>
                                }
                            }).collect::<Vec<_>>()}
                        </select>
                    </div>
                </div>
            </header>

            <Show when=move || loading.get() && shows.get().is_empty()>
                <SkeletonGrid count=8 />
            </Show>

            <Show when=move || error.get().is_some() && !loading.get()>
                <div class="error-state">
                    <h3>"Unable to load TV shows"</h3>
                    <p>{move || error.get().unwrap_or_default()}</p>
                    <Button class="btn-primary" on_click=Callback::new(move |_| load_data(()))>"Retry"</Button>
                </div>
            </Show>

            <Show when=move || !shows.get().is_empty() && !loading.get()>
                <div class="content-grid">
                    {show_list}
                </div>
            </Show>

            <Show when=move || page.get() < total_pages.get() && !shows.get().is_empty()>
                <div class="load-more-container">
                    <Button class="btn-primary" on_click=Callback::new(load_more) disabled=loading>
                        {move || if loading.get() { "Loading..." } else { "Load More" }}
                    </Button>
                </div>
            </Show>

            <Show when=move || shows.get().is_empty() && !loading.get() && error.get().is_none()>
                <div class="empty-state">
                    <h3>"No TV shows found"</h3>
                    <p>"Try adjusting your filters"</p>
                </div>
            </Show>
        </div>
    }
}

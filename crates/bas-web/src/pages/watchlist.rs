use crate::api::{fetch_title_detail, fetch_watchlist, remove_from_watchlist};
use crate::format_year;
use crate::poster_url;
use crate::types::{TitleDetail, WatchlistEntry};
use crate::ui::*;
use leptos::*;
use leptos_router::*;

#[component]
pub fn Watchlist() -> impl IntoView {
    let (watchlist, set_watchlist) = create_signal(Vec::<WatchlistEntry>::new());
    let (loading, set_loading) = create_signal(true);
    let (error, set_error) = create_signal(None::<String>);
    let (details, set_details) =
        create_signal(std::collections::HashMap::<u32, TitleDetail>::new());

    // Fetch watchlist on mount
    create_effect(move |_| {
        spawn_local(async move {
            set_loading.set(true);
            match fetch_watchlist().await {
                Ok(list) => {
                    set_watchlist.set(list);
                    // Fetch details for each item
                    for entry in &watchlist.get() {
                        if let Ok(Some(detail)) = fetch_title_detail(entry.tmdb_id).await {
                            set_details.update(|map| {
                                map.insert(entry.tmdb_id, detail);
                            });
                        }
                    }
                }
                Err(e) => set_error.set(Some(e)),
            }
            set_loading.set(false);
        });
    });

    let remove_item = move |tmdb_id: u32| {
        spawn_local(async move {
            if let Err(e) = remove_from_watchlist(tmdb_id).await {
                set_error.set(Some(e));
            } else {
                set_watchlist.update(|list| list.retain(|entry| entry.tmdb_id != tmdb_id));
            }
        });
    };

    view! {
        <div class="page-container">
            <div class="page-header">
                <h1 class="page-title">"My Watchlist"</h1>
                <p class="page-subtitle">"Movies and shows you've saved for later"</p>
            </div>

            {move || error.get().map(|e| view! {
                <div class="alert alert-error">{e}</div>
            })}

            <Show when=move || loading.get() fallback=move || {
                view! {
                    <div class="watchlist-grid">
                        {move || watchlist.get().into_iter().map(|entry| {
                            let detail = details.get().get(&entry.tmdb_id).cloned();
                            let title = detail.as_ref().map(|d| d.title.clone()).unwrap_or_else(|| "Loading...".to_string());
                            let poster = detail.as_ref().and_then(|d| d.poster_path.clone());
                            let year = detail.as_ref().and_then(|d| d.release_year);
                            let kind = detail.as_ref().map(|d| d.kind.clone()).unwrap_or_default();
                            let tmdb_id = entry.tmdb_id;

                            view! {
                                <A href=format!("/{}/{}", kind.to_lowercase(), tmdb_id) class="movie-card">
                                    <div class="movie-poster">
                                        <img src=poster_url(poster.as_deref(), "w342") alt=title.clone() loading="lazy" />
                                        <div class="movie-overlay">
                                            <span class="watchlist-badge">{entry.status.replace('_', " ")}</span>
                                            <button
                                                class="remove-btn"
                                                on:click=move |ev| {
                                                    ev.prevent_default();
                                                    ev.stop_propagation();
                                                    remove_item(tmdb_id);
                                                }
                                            >
                                                "×"
                                            </button>
                                        </div>
                                    </div>
                                    <div class="movie-info">
                                        <h3 class="movie-title">{title}</h3>
                                        <p class="movie-meta">{format_year(year)} - {kind}</p>
                                    </div>
                                </A>
                            }
                        }).collect_view()}
                    </div>

                    <Show when=move || watchlist.get().is_empty() fallback=|| ()>
                        <div class="empty-state">
                            <h3>"Your watchlist is empty"</h3>
                            <p>"Add movies and shows you want to watch later"</p>
                            <A href="/" class="btn btn-primary">"Browse Catalog"</A>
                        </div>
                    </Show>
                }
            }>
                <div class="skeleton-grid">
                    { (0..8).map(|_| view! {
                        <div class="skeleton-card">
                            <div class="skeleton-poster" />
                            <div class="skeleton-text" />
                            <div class="skeleton-text short" />
                        </div>
                    }).collect_view() }
                </div>
            </Show>
        </div>
    }
}

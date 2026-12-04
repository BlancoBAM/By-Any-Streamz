use crate::api::{fetch_all_progress, fetch_continue_watching};
use crate::format_year;
use crate::poster_url;
use crate::types::{ProgressEntry, RecommendationResponse};
use crate::ui::*;
use leptos::*;
use leptos_router::*;

#[component]
pub fn ContinueWatching() -> impl IntoView {
    let (items, set_items) = create_signal(Vec::<RecommendationResponse>::new());
    let (progress, set_progress) = create_signal(Vec::<ProgressEntry>::new());
    let (loading, set_loading) = create_signal(true);
    let (error, set_error) = create_signal(None::<String>);

    // Fetch continue watching recommendations
    create_effect(move |_| {
        spawn_local(async move {
            set_loading.set(true);
            match fetch_continue_watching().await {
                Ok(list) => set_items.set(list),
                Err(e) => set_error.set(Some(e)),
            }
            // Also fetch all progress for detailed view
            if let Ok(p) = fetch_all_progress().await {
                set_progress.set(p);
            }
            set_loading.set(false);
        });
    });

    let format_time = move |sec: u64| -> String {
        let hours = sec / 3600;
        let mins = (sec % 3600) / 60;
        if hours > 0 {
            format!("{}h {}m", hours, mins)
        } else {
            format!("{}m", mins)
        }
    };

    view! {
        <div class="page-container">
            <div class="page-header">
                <h1 class="page-title">"Continue Watching"</h1>
                <p class="page-subtitle">"Pick up where you left off"</p>
            </div>

            {move || error.get().map(|e| view! {
                <div class="alert alert-error">{e}</div>
            })}

            <Show when=move || loading.get() fallback=move || {
                view! {
                    <div class="continue-grid">
                        {move || items.get().into_iter().map(|item| {
                            let prog = item.progress.clone();
                            let position = prog.as_ref().map(|p| p.position_sec).unwrap_or(0);
                            let duration = prog.as_ref().map(|p| p.duration_sec).unwrap_or(None);
                            let progress_pct = prog.as_ref().map(|p| p.progress_percent).unwrap_or(0.0);
                            let season = prog.as_ref().and_then(|p| p.season);
                            let episode = prog.as_ref().and_then(|p| p.episode);
                            let tmdb_id = item.tmdb_id;
                            let kind = item.kind.clone();
                            let title = item.title.clone();

                            view! {
                                <A href=format!("/{}/{}", kind, tmdb_id) class="continue-card">
                                    <div class="continue-poster">
                                        <img src=poster_url(item.poster_path.as_deref(), "w342") alt=title.clone() loading="lazy" />
                                        <div class="progress-overlay">
                                            <div class="progress-bar">
                                                <div class="progress-fill" style=format!("width: {}%", progress_pct) />
                                            </div>
                                            <span class="progress-text">
                                                {format_time(position)}
                                                {duration.map(|d| format!(" / {}", format_time(d))).unwrap_or_default()}
                                            </span>
                                        </div>
                                        {season.map(|s| episode.map(|e| view! {
                                            <span class="episode-badge">"S"{s}"E"{e}</span>
                                        })).flatten()}
                                    </div>
                                    <div class="continue-info">
                                        <h3 class="continue-title">{title}</h3>
                                        <p class="continue-meta">
                                            {format_year(item.release_year)} - {kind}
                                            {prog.map(|_| " - In Progress").unwrap_or_default()}
                                        </p>
                                    </div>
                                </A>
                            }
                        }).collect_view()}
                    </div>

                    <Show when=move || items.get().is_empty() fallback=|| ()>
                        <div class="empty-state">
                            <h3>"Nothing in progress"</h3>
                            <p>"Start watching something to see it here"</p>
                            <A href="/" class="btn btn-primary">"Browse Catalog"</A>
                        </div>
                    </Show>
                }
            }>
                <div class="skeleton-grid">
                    { (0..6).map(|_| view! {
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

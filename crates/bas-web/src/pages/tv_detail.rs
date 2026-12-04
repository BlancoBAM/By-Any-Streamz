use crate::ThemeState;
use crate::api::{fetch_sources, fetch_title_detail};
use crate::types::TitleDetail;
use crate::ui::*;
use leptos::*;
use leptos_router::*;

#[component]
pub fn TvDetail() -> impl IntoView {
    let theme = use_context::<ThemeState>().expect("theme context");
    let params = use_params_map();
    let id = move || {
        params
            .get()
            .get("id")
            .and_then(|v| v.parse::<u32>().ok())
            .unwrap_or(0)
    };

    let (detail, set_detail) = create_signal::<Option<TitleDetail>>(None);
    let (sources, set_sources) = create_signal::<Vec<crate::types::SourceCandidate>>(Vec::new());
    let (loading, set_loading) = create_signal(true);
    let (error, set_error) = create_signal::<Option<String>>(None);
    let (player_open, set_player_open) = create_signal(false);
    let (play_url, set_play_url) = create_signal::<Option<String>>(None);
    let (selected_season, set_selected_season) = create_signal(1u32);

    let load = move |_| {
        let id_val = id();
        if id_val == 0 {
            return;
        }
        set_loading.set(true);
        set_error.set(None);

        spawn_local(async move {
            match fetch_title_detail(id_val).await {
                Ok(Some(d)) => set_detail.set(Some(d)),
                Ok(None) => set_error.set(Some("Title not found".into())),
                Err(e) => set_error.set(Some(e)),
            }
        });

        spawn_local(async move {
            match fetch_sources(id_val).await {
                Ok(s) => set_sources.set(s),
                Err(_) => set_sources.set(Vec::new()),
            }
            set_loading.set(false);
        });
    };

    create_effect(move |_| {
        load(());
    });

    let handle_play = move |url: String| {
        set_play_url.set(Some(url));
        set_player_open.set(true);
    };

    let handle_close_player = move |_: web_sys::MouseEvent| {
        set_player_open.set(false);
        set_play_url.set(None);
    };

    let rating = move || {
        detail
            .get()
            .unwrap_or_default()
            .rating
            .map(|r| format!("{:.1}", r))
            .unwrap_or_else(|| "N/A".to_string())
    };
    let year = move || {
        detail
            .get()
            .unwrap_or_default()
            .release_year
            .map(|y| y.to_string())
            .unwrap_or_default()
    };

    let genre_badges = move || {
        let d = detail.get().unwrap_or_default();
        d.genres
            .iter()
            .map(|g| {
                let g = g.clone();
                view! { <Badge>{g}</Badge> }
            })
            .collect::<Vec<_>>()
    };

    let source_list = move || {
        sources.get().into_iter().map(|s| {
            view! {
                <div class="movie-card">
                    <div class="movie-info" style="padding:1rem;">
                        <div class="movie-title">{s.provider.clone()}</div>
                        <div class="movie-year">{s.quality.clone().unwrap_or_default()}</div>
                        <Button class="btn-primary btn-full btn-sm" on_click=Callback::new(move |_| handle_play(s.url.clone()))>"Play"</Button>
                    </div>
                </div>
            }
        }).collect::<Vec<_>>()
    };

    let season_tabs = move || {
        (1..=4).map(|s| {
            let is_active = move || selected_season.get() == s;
            let set_season = move |_| set_selected_season.set(s);
            view! {
                <button class=move || if is_active() { "chip active" } else { "chip" } on:click=set_season>
                    {format!("Season {}", s)}
                </button>
            }
        }).collect::<Vec<_>>()
    };

    let episode_cards = move || {
        (1..=8)
            .map(|ep| {
                view! {
                    <div class="episode-card">
                        <div class="episode-thumb"></div>
                        <div class="episode-number">{format!("E{}", ep)}</div>
                        <div class="episode-title">{format!("Episode {}", ep)}</div>
                    </div>
                }
            })
            .collect::<Vec<_>>()
    };

    view! {
        <div class="app-main">
            <Show when=move || loading.get()>
                <SkeletonGrid count=4 />
            </Show>

            <Show when=move || error.get().is_some() && !loading.get()>
                <div class="error-state">
                    <h3>{move || error.get().unwrap_or_default()}</h3>
                    <Button class="btn-primary" on_click=Callback::new(move |_| load(()))>"Retry"</Button>
                </div>
            </Show>

            <Show when=move || detail.get().is_some() && !loading.get()>
                <div class="detail-layout">
                    <div class="detail-hero">
                        <div class="detail-backdrop">
                            <img src=move || crate::types::backdrop_url(detail.get().as_ref().and_then(|d| d.backdrop_path.as_ref()).cloned().as_deref()) alt="backdrop" />
                        </div>
                        <div class="detail-overlay"></div>
                        <div class="detail-info">
                            <div class="detail-meta">
                                <Badge class="kind">{move || detail.get().as_ref().map(|d| d.kind.clone()).unwrap_or_default()}</Badge>
                                <span>{year()}</span>
                                <Badge class="accent">{rating()}</Badge>
                            </div>
                            <h1 class="detail-title">{move || detail.get().as_ref().map(|d| d.title.clone()).unwrap_or_default()}</h1>
                            <p class="detail-overview">{move || detail.get().as_ref().and_then(|d| d.overview.clone()).unwrap_or_else(|| "No overview available.".into())}</p>
                            <div class="detail-actions">
                                <Show when=move || sources.get().first().is_some()>
                                    <Button class="btn-primary btn-full" on_click=Callback::new(move |_| {
                                        if let Some(first) = sources.get().first() {
                                            handle_play(first.url.clone());
                                        }
                                    })>"Play Now"</Button>
                                </Show>
                                <Button class="btn-ghost" on_click=Callback::new(move |_| {})>"Add to Watchlist"</Button>
                            </div>
                            <Show when=move || !detail.get().as_ref().map(|d| d.genres.is_empty()).unwrap_or(true)>
                                <div class="detail-meta" style="margin-top:1rem;">
                                    {genre_badges}
                                </div>
                            </Show>
                        </div>
                    </div>

                    <div class="detail-sections">
                        <div class="detail-card">
                            <div class="detail-card-header">
                                <h3>"Seasons"</h3>
                            </div>
                            <div style="padding: 1rem 1.5rem;">
                                <div style="display:flex;gap:0.5rem;overflow-x:auto;margin-bottom:1rem;">
                                    {season_tabs}
                                </div>
                            </div>
                        </div>

                        <div class="detail-card">
                            <div class="detail-card-header">
                                <h3>"Episodes"</h3>
                            </div>
                            <div class="episodes-grid">
                                {episode_cards}
                            </div>
                        </div>
                    </div>
                </div>
            </Show>
        </div>
    }
}

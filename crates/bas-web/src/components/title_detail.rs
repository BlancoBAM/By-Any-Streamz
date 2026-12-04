use leptos::*;
use leptos_router::*;
use crate::types::{TitleDetail, SourceCandidate};
use crate::api::fetch_sources;
use crate::components::Player;

#[component]
pub fn TitleDetail(
    title_id: u32,
    on_close: Callback<()>,
    on_play: Callback<String>,
) -> impl IntoView {
    let (detail, set_detail) = create_signal::<Option<TitleDetail>>(None);
    let (sources, set_sources) = create_signal::<Vec<SourceCandidate>>(Vec::new());
    let (loading, set_loading) = create_signal(true);
    let (error, set_error) = create_signal::<Option<String>>(None);
    let (show_player, set_show_player) = create_signal(false);
    let (selected_source, set_selected_source) = create_signal::<Option<String>>(None);
    
    // Fetch title detail
    create_effect(move |_| {
        set_loading.set(true);
        let id = title_id;
        spawn_local(async move {
            match crate::api::fetch_title_detail(id).await {
                Ok(Some(d)) => {
                    set_detail.set(Some(d));
                    set_loading.set(false);
                }
                Ok(None) => {
                    set_error.set(Some("Title not found".to_string()));
                    set_loading.set(false);
                }
                Err(e) => {
                    set_error.set(Some(e));
                    set_loading.set(false);
                }
            }
        });
    });
    
    // Fetch sources when detail loads
    create_effect(move |_| {
        if detail.get().is_some() && sources.get().is_empty() {
            let id = title_id;
            spawn_local(async move {
                match fetch_sources(id).await {
                    Ok(s) => set_sources.set(s),
                    Err(e) => set_error.set(Some(e)),
                }
            });
        }
    });
    
    let on_play_clone = on_play.clone();
    let handle_play = move |url: String| {
        set_selected_source.set(Some(url.clone()));
        set_show_player.set(true);
        on_play_clone.call(url);
    };
    
    let on_play_clone2 = on_play.clone();
    let handle_source_click = move |url: String| {
        handle_play(url);
    };
    
    let on_close_clone = on_close.clone();
    view! {
        <Show when=move || !loading.get() fallback=|| view! { <div class="modal-loading">"Loading..."</div> }>
            <div class="overlay" role="dialog" aria_modal="true" aria_labelledby="dTitle">
                <div class="modal">
                    <button class="modal-close" on:click=move |_| on_close_clone.call(()) attr:aria-label="Close">
                        <svg width="24" height="24" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2">
                            <path d="M18 6L6 18M6 6l12 12"></path>
                        </svg>
                    </button>
                    
                    <Show when=move || detail.get().is_some() fallback=|| view! { <div class="modal-error">"Title not found"</div> }>
                        {move || detail.get().map(|title| {
                            let poster = crate::types::poster_url(title.poster_path.as_ref(), "w500");
                            let backdrop = crate::types::backdrop_url(title.backdrop_path.as_ref());
                            let year = crate::types::format_year(title.release_year);
                            let runtime = crate::types::format_runtime(title.runtime);
                            let rating = crate::types::format_rating(title.rating);
                            let genres = title.genres.join(" / ");
                            let kind = title.kind.clone();
                            
                            view! {
                                <div class="modal-backdrop" style=format!("background-image: url('{}')", backdrop)></div>
                                <div class="modal-content">
                                    <div class="modal-poster">
                                        <img src=poster alt=format!("{} poster", title.title) />
                                    </div>
                                    <div class="modal-info">
                                        <h1 id="dTitle">{title.title}</h1>
                                        <div class="modal-badges">
                                            <span class="badge">{kind}</span>
                                            <span class="badge">{year}</span>
                                            <span class="badge">{runtime}</span>
                                            <span class="badge imdb">{"IMDb "}{rating}</span>
                                            <span class="badge plain">{genres}</span>
                                        </div>
                                        <p class="modal-overview">{title.overview.unwrap_or_default()}</p>
                                        
                                        <div class="modal-sources">
                                            <h3>"Available Sources"</h3>
                                            <Show when=move || !sources.get().is_empty() fallback=|| view! { <p class="no-sources">"No sources available"</p> }>
                                                <div class="source-list">
                                                    {move || sources.get().into_iter().map(|src| {
                                                        let provider = src.provider.clone();
                                                        let url = src.url.clone();
                                                        let quality = src.quality.clone().unwrap_or_default();
                                                        let healthy = src.healthy;
                                                        
                                                        view! {
                                                            <button
                                                                class=move || format!("source-btn {}", if healthy { "" } else { "unhealthy" })
                                                                on:click=move |_| handle_source_click(url.clone())
                                                            >
                                                                <span class="source-provider">{provider}</span>
                                                                <span class="source-quality">{quality}</span>
                                                                <span class=move || if healthy { "source-healthy" } else { "source-unhealthy" }>
                                                                    {if healthy { "● Healthy" } else { "○ Unhealthy" }}
                                                                </span>
                                                            </button>
                                                        }
                                                    }).collect::<Vec<_>>()}
                                                </div>
                                            </Show>
                                        </div>
                                    </div>
                                </div>
                            }
                        })}
                    </Show>
                </div>
            </div>
        </Show>
        
        <Show when=move || show_player.get()>
            {move || selected_source.get().map(|url| view! {
                <Player 
                    src=url 
                    on_close=Callback::new(move |_| {
                        set_show_player.set(false);
                        set_selected_source.set(None);
                    })
                />
            })}
        </Show>
    }
}
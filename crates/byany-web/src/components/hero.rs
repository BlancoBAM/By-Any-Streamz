use leptos::*;
use crate::types::SearchResult;

#[component]
pub fn Hero(
    featured_title: Option<SearchResult>,
    on_play: Callback<u32>,
    on_info: Callback<u32>,
) -> impl IntoView {
    let (featured, set_featured) = create_signal(featured_title);
    
    // Load featured title on mount
    create_effect(move |_| {
        if featured.get().is_none() {
            spawn_local(async move {
                if let Ok(titles) = crate::api::fetch_featured().await {
                    if let Some(first) = titles.first() {
                        set_featured.set(Some(first.clone()));
                    }
                }
            });
        }
    });

    let on_play_clone = on_play.clone();
    let on_info_clone = on_info.clone();
    
    view! {
        <section class="hero" id="home">
            <div class="hero-bg">
                <img src={move || featured.get().as_ref().and_then(|t| t.poster_path.as_ref()).map(|p| crate::types::backdrop_url(Some(p))).unwrap_or_default()} alt="" />
            </div>
            <div class="hero-inner">
                <h1 class="brand">"BAM"<span class="wood">"W"<span class="flick">"O"</span>"OD"</span></h1>
                <div class="neon-reflect" aria_hidden="true"></div>
                <p class="tagline">"Press play. "<em>"Vibe out."</em></p>
                
                <div class="hero-feature">
                    <Show when=move || featured.get().is_some() fallback=|| view! { <div class="loading">"Loading featured..."</div> }>
                        {move || featured.get().map(|title| {
                            let id = title.tmdb_id;
                            let title_clone = title.title.clone();
                            let title_for_aria = title_clone.clone();
                            let overview = "A featured premiere.".to_string();
                            let year = crate::types::format_year(title.release_year);
                            let runtime = "N/A".to_string();
                            let rating = crate::types::format_rating(title.rating);
                            let kind = title.kind.clone();
                            let genres = vec!["Sci-Fi".to_string(), "Adventure".to_string()];
                            
                            let on_play_clone2 = on_play_clone.clone();
                            let on_info_clone2 = on_info_clone.clone();
                            
                            view! {
                                <span class="kicker">"Featured Premiere"</span>
                                <h2>{title_clone}</h2>
                                <div class="badges">
                                    <span class="badge">"PG-13"</span>
                                    <span class="badge">{runtime}</span>
                                    <span class="badge imdb">{"IMDb "}{rating}</span>
                                    <span class="badge plain">{year} " · " {kind} " · " {genres.join(" / ")}</span>
                                </div>
                                <p>{overview}</p>
                                <div class="hero-actions">
                                    <button 
                                        class="play-fab" 
                                        attr:aria-label=format!("Play {}", title_for_aria)
                                        on:click=move |_| on_play_clone2.call(id)
                                    >
                                        <svg width="20" height="20" viewBox="0 0 24 24" fill="currentColor" aria_hidden="true">
                                            <path d="M7 4.8v14.4c0 .9 1 1.5 1.8 1L20 13a1.2 1.2 0 0 0 0-2L8.8 3.9C8 3.4 7 4 7 4.8Z"></path>
                                        </svg>
                                    </button>
                                    <button 
                                        class="btn btn-red" 
                                        on:click=move |_| on_play_clone2.call(id)
                                    >
                                        <svg width="16" height="16" viewBox="0 0 24 24" fill="currentColor" aria_hidden="true">
                                            <path d="M7 4.8v14.4c0 .9 1 1.5 1.8 1L20 13a1.2 1.2 0 0 0 0-2L8.8 3.9C8 3.4 7 4 7 4.8Z"></path>
                                        </svg>
                                        "Watch Now"
                                    </button>
                                    <button 
                                        class="btn btn-ghost" 
                                        on:click=move |_| on_info_clone2.call(id)
                                    >
                                        "More Info"
                                    </button>
                                </div>
                            }
                        })}
                    </Show>
                </div>
            </div>
        </section>
    }
}
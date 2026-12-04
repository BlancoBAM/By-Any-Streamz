use crate::MOODS;
use crate::api::{
    fetch_continue_watching, fetch_general_recommendations, fetch_genre_recommendations,
    fetch_mood_recommendations, get_mood, set_mood,
};
use crate::format_year;
use crate::poster_url;
use crate::types::{MoodRequest, RecommendationResponse};
use crate::ui::*;
use bas_common::Mood;
use leptos::*;
use leptos_router::*;

#[component]
pub fn Recommendations() -> impl IntoView {
    let (active_tab, set_active_tab) = create_signal("mood".to_string());
    let (mood_items, set_mood_items) = create_signal(Vec::<RecommendationResponse>::new());
    let (genre_items, set_genre_items) = create_signal(Vec::<RecommendationResponse>::new());
    let (general_items, set_general_items) = create_signal(Vec::<RecommendationResponse>::new());
    let (continue_items, set_continue_items) = create_signal(Vec::<RecommendationResponse>::new());
    let (loading, set_loading) = create_signal(true);
    let (error, set_error) = create_signal(None::<String>);
    let (selected_mood, set_selected_mood) = create_signal(None::<Mood>);
    let (current_mood, set_current_mood) = create_signal(None::<String>);

    // Fetch current mood
    create_effect(move |_| {
        spawn_local(async move {
            if let Ok(resp) = get_mood().await {
                set_current_mood.set(resp.mood);
            }
        });
    });

    // Fetch recommendations for each tab
    let load_recommendations = move |tab: String| {
        set_loading.set(true);
        set_error.set(None);
        match tab.as_str() {
            "mood" => {
                if let Some(mood) = selected_mood.get() {
                    spawn_local(async move {
                        match fetch_mood_recommendations(&mood.to_string()).await {
                            Ok(items) => set_mood_items.set(items),
                            Err(e) => set_error.set(Some(e)),
                        }
                        set_loading.set(false);
                    });
                } else {
                    set_mood_items.set(vec![]);
                    set_loading.set(false);
                }
            }
            "genre" => {
                spawn_local(async move {
                    match fetch_genre_recommendations().await {
                        Ok(items) => set_genre_items.set(items),
                        Err(e) => set_error.set(Some(e)),
                    }
                    set_loading.set(false);
                });
            }
            "general" => {
                spawn_local(async move {
                    match fetch_general_recommendations().await {
                        Ok(items) => set_general_items.set(items),
                        Err(e) => set_error.set(Some(e)),
                    }
                    set_loading.set(false);
                });
            }
            "continue" => {
                spawn_local(async move {
                    match fetch_continue_watching().await {
                        Ok(items) => set_continue_items.set(items),
                        Err(e) => set_error.set(Some(e)),
                    }
                    set_loading.set(false);
                });
            }
            _ => set_loading.set(false),
        }
    };

    // Load initial tab
    create_effect(move |_| {
        load_recommendations(active_tab.get());
    });

    let handle_mood_select = move |mood: Mood| {
        set_selected_mood.set(Some(mood));
        spawn_local(async move {
            let req = MoodRequest {
                mood: mood.to_string(),
            };
            if let Err(e) = set_mood(req).await {
                set_error.set(Some(e));
            } else {
                set_current_mood.set(Some(mood.to_string()));
                load_recommendations("mood".to_string());
            }
        });
    };

    view! {
        <div class="page-container">
            <div class="page-header">
                <h1 class="page-title">"Recommendations"</h1>
                <p class="page-subtitle">"Discover your next favorite"</p>
            </div>

            {move || error.get().map(|e| view! {
                <div class="alert alert-error">{e}</div>
            })}

            // Mood Picker (only shown on Mood tab)
            <Show when=move || active_tab.get() == "mood">
                <div class="mood-picker-section">
                    <h3 class="section-title">"How are you feeling?"</h3>
                    <div class="mood-grid">
                        {MOODS.iter().map(|mood| {
                            let is_selected = selected_mood.get() == Some(*mood);
                            let is_current = current_mood.get().as_deref() == Some(&mood.to_string());
                            view! {
                                <button
                                    class=format!("mood-btn {}", if is_selected { "active" } else if is_current { "current" } else { "" })
                                    on:click=move |_| handle_mood_select(*mood)
                                >
                                    <span class="mood-icon">{mood_icon(*mood)}</span>
                                    <span class="mood-label">{format!("{:?}", mood)}</span>
                                </button>
                            }
                        }).collect_view()}
                    </div>
                    {move || current_mood.get().map(|m| view! {
                        <p class="current-mood">"Current mood: "{m}</p>
                    })}
                </div>
            </Show>

            // Tab Navigation
            <div class="recommendations-tabs">
                <button
                    class=format!("tab-btn {}", if active_tab.get() == "mood" { "active" } else { "" })
                    on:click=move |_| set_active_tab.set("mood".to_string())
                >
                    "For Your Mood"
                </button>
                <button
                    class=format!("tab-btn {}", if active_tab.get() == "genre" { "active" } else { "" })
                    on:click=move |_| set_active_tab.set("genre".to_string())
                >
                    "By Genre"
                </button>
                <button
                    class=format!("tab-btn {}", if active_tab.get() == "general" { "active" } else { "" })
                    on:click=move |_| set_active_tab.set("general".to_string())
                >
                    "Recommended"
                </button>
                <button
                    class=format!("tab-btn {}", if active_tab.get() == "continue" { "active" } else { "" })
                    on:click=move |_| set_active_tab.set("continue".to_string())
                >
                    "Continue Watching"
                </button>
            </div>

            // Content
            <Show when=move || loading.get() fallback=move || {
                let items = match active_tab.get().as_str() {
                    "mood" => mood_items.get(),
                    "genre" => genre_items.get(),
                    "general" => general_items.get(),
                    "continue" => continue_items.get(),
                    _ => vec![],
                };

                view! {
                    <div class="recommendations-grid">
                        {items.iter().cloned().map(|item| {
                            let prog = item.progress.as_ref();
                            let position = prog.map(|p| p.position_sec).unwrap_or(0);
                            let duration = prog.map(|p| p.duration_sec).unwrap_or(None);
                            let progress_pct = prog.map(|p| p.progress_percent).unwrap_or(0.0);
                            let season = prog.and_then(|p| p.season);
                            let episode = prog.and_then(|p| p.episode);
                            let tmdb_id = item.tmdb_id;
                            let kind = item.kind.clone();
                            let title = item.title.clone();

                            view! {
                                <A href=format!("/{}/{}", kind, tmdb_id) class="recommendation-card">
                                    <div class="recommendation-poster">
                                        <img src=poster_url(item.poster_path.as_deref(), "w342") alt=title.clone() loading="lazy" />
                                        <div class="recommendation-badge">{item.reason_type}</div>
                                        {if active_tab.get() == "continue" {
                                            view! {
                                                <div class="progress-overlay">
                                                    <div class="progress-bar">
                                                        <div class="progress-fill" style=format!("width: {}%", progress_pct) />
                                                    </div>
                                                </div>
                                            }
                                        } else {
                                            view! { <div></div> }
                                        }}
                                        {season.map(|s| episode.map(|e| view! {
                                            <span class="episode-badge">"S"{s}"E"{e}</span>
                                        })).flatten()}
                                    </div>
                                    <div class="recommendation-info">
                                        <h3 class="recommendation-title">{title}</h3>
                                        <p class="recommendation-reason">{item.reason}</p>
                                        <p class="recommendation-meta">{format_year(item.release_year)} - {kind}</p>
                                    </div>
                                </A>
                            }
                        }).collect_view()}
                    </div>

                    <Show when=move || items.is_empty() fallback=|| ()>
                        <div class="empty-state">
                            <h3>"No recommendations yet"</h3>
                            <p>{move || match active_tab.get().as_str() {
                                "mood" => "Select a mood above to get personalized recommendations",
                                "genre" => "Rate some content to get genre-based recommendations",
                                "general" => "Watch more content to get personalized recommendations",
                                "continue" => "Start watching something to see it here",
                                _ => "No recommendations available",
                            }}</p>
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

fn mood_icon(mood: Mood) -> &'static str {
    match mood {
        Mood::Chill => "😌",
        Mood::Hype => "🔥",
        Mood::Scary => "👻",
        Mood::FeelGood => "😊",
        Mood::Thoughtful => "🤔",
        Mood::Nostalgic => "📼",
    }
}

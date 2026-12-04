use crate::MOODS;
use crate::ThemeState;
use crate::api::{fetch_source_health, get_mood, reorder_sources, set_mood, trakt_sync};
use crate::types::{MoodRequest, ReorderSourcesRequest, SourceHealth};
use crate::ui::*;
use bas_common::Mood;
use leptos::*;
use leptos_router::*;

#[component]
pub fn Settings() -> impl IntoView {
    let theme = use_context::<ThemeState>().expect("theme context");
    let navigate = use_navigate();
    let navigate = std::rc::Rc::new(navigate);

    let current_theme = theme.theme.get();
    let current_accent = theme.accent.get();
    let subtitle_size = theme.subtitle_size.get();
    let subtitle_color = theme.subtitle_color.get();

    let set_theme = move |t: Theme| {
        theme.theme.set(t);
        theme.apply_css();
    };

    let set_accent = move |a: Accent| {
        theme.accent.set(a);
        theme.apply_css();
    };

    let reset_handler = Callback::new(move |_| {
        set_theme(Theme::Dark);
        set_accent(Accent::Blue);
        theme.subtitle_size.set(1.0);
        theme.subtitle_color.set("#ffffff".into());
        theme.apply_css();
    });

    // Source health state
    let (source_health, set_source_health) = create_signal(Vec::<SourceHealth>::new());
    let (health_loading, set_health_loading) = create_signal(true);
    let (health_error, set_health_error) = create_signal(None::<String>);

    // Fetch source health
    create_effect(move |_| {
        spawn_local(async move {
            set_health_loading.set(true);
            match fetch_source_health().await {
                Ok(list) => set_source_health.set(list),
                Err(e) => set_health_error.set(Some(e)),
            }
            set_health_loading.set(false);
        });
    });

    // Reorder sources
    let handle_reorder = move |new_order: Vec<String>| {
        let req = ReorderSourcesRequest {
            ordered_sources: new_order,
        };
        spawn_local(async move {
            if let Err(e) = reorder_sources(req).await {
                set_health_error.set(Some(e));
            } else {
                // Refresh health after reorder
                if let Ok(list) = fetch_source_health().await {
                    set_source_health.set(list);
                }
            }
        });
    };

    // Trakt sync
    let (trakt_syncing, set_trakt_syncing) = create_signal(false);
    let (trakt_message, set_trakt_message) = create_signal(None::<String>);

    let handle_trakt_sync = Callback::new(move |_| {
        set_trakt_syncing.set(true);
        set_trakt_message.set(None);
        spawn_local(async move {
            match trakt_sync().await {
                Ok(resp) => {
                    set_trakt_message.set(Some(format!("Synced {} items from Trakt", resp.synced)));
                }
                Err(e) => set_trakt_message.set(Some(format!("Sync failed: {}", e))),
            }
            set_trakt_syncing.set(false);
        });
    });

    // Mood picker
    let (current_mood, set_current_mood) = create_signal(None::<String>);

    create_effect(move |_| {
        spawn_local(async move {
            if let Ok(resp) = get_mood().await {
                set_current_mood.set(resp.mood);
            }
        });
    });

    let handle_mood_select = move |mood: Mood| {
        spawn_local(async move {
            let req = MoodRequest {
                mood: mood.to_string(),
            };
            if let Err(e) = set_mood(req).await {
                set_health_error.set(Some(e));
            } else {
                set_current_mood.set(Some(mood.to_string()));
            }
        });
    };

    // Logout handler
    let handle_logout = Callback::new(move |_| {
        let navigate = navigate.clone();
        spawn_local(async move {
            crate::api::api_logout().await.ok();
            // Clear localStorage
            if let Some(storage) = web_sys::window().and_then(|w| w.local_storage().ok().flatten())
            {
                let _ = storage.remove_item("auth_token");
            }
            navigate("/", Default::default());
        });
    });

    view! {
        <div class="app-main settings-page">
            <h2>"Settings"</h2>

            <div class="settings-section">
                <h3>"Appearance"</h3>

                <div class="settings-item">
                    <span class="settings-label">"Theme"</span>
                    <select class="theme-select" prop:value=move || current_theme.as_str().to_string() on:change=move |ev| {
                        let val = event_target_value(&ev);
                        let t = match val.as_str() {
                            "light" => Theme::Light,
                            "system" => Theme::System,
                            _ => Theme::Dark,
                        };
                        set_theme(t);
                    }>
                        <option value="dark">"Dark"</option>
                        <option value="light">"Light"</option>
                        <option value="system">"System"</option>
                    </select>
                </div>

                <div class="settings-item">
                    <span class="settings-label">"Accent Color"</span>
                    <select class="accent-select" prop:value=move || current_accent.name().to_string() on:change=move |ev| {
                        let val = event_target_value(&ev);
                        let a = match val.as_str() {
                            "Purple" => Accent::Purple,
                            "Pink" => Accent::Pink,
                            "Emerald" => Accent::Emerald,
                            "Amber" => Accent::Amber,
                            "Rose" => Accent::Rose,
                            _ => Accent::Blue,
                        };
                        set_accent(a);
                    }>
                        <option value="Blue">"Blue"</option>
                        <option value="Purple">"Purple"</option>
                        <option value="Pink">"Pink"</option>
                        <option value="Emerald">"Emerald"</option>
                        <option value="Amber">"Amber"</option>
                        <option value="Rose">"Rose"</option>
                    </select>
                </div>
            </div>

            <div class="settings-section">
                <h3>"Subtitles"</h3>

                <div class="settings-item">
                    <span class="settings-label">"Text Size"</span>
                    <div class="subtitle-size">
                        <input
                            type="range"
                            min="0.8"
                            max="1.6"
                            step="0.1"
                            prop:value=subtitle_size
                            class="subtitle-slider"
                        />
                        <span class="settings-value">{move || format!("{:.1}x", theme.subtitle_size.get())}</span>
                    </div>
                </div>

                <div class="settings-item">
                    <span class="settings-label">"Text Color"</span>
                    <input
                        type="color"
                        prop:value=subtitle_color
                        class="subtitle-slider"
                        style="width:2rem;height:2rem;padding:0;border-radius:var(--radius-sm);cursor:pointer;"
                    />
                </div>
            </div>

            <div class="settings-section">
                <h3>"Streaming Sources"</h3>
                <p class="settings-description">"Drag to reorder sources by priority. Failed sources are automatically skipped after 5 consecutive failures."</p>

                <Show when=move || health_loading.get() fallback=move || {
                    view! {
                        <div class="source-health-list">
                            {move || source_health.get().into_iter().enumerate().map(|(idx, health)| {
                                let success_rate = if health.success_count + health.fail_count > 0 {
                                    (health.success_count as f64 / (health.success_count + health.fail_count) as f64 * 100.0) as u32
                                } else {
                                    100
                                };
                                let is_healthy = health.fail_count < 5;

                                view! {
                                    <div class=format!("source-health-item {}", if !is_healthy { "unhealthy" } else { "" })>
                                        <div class="source-drag-handle" title="Drag to reorder">"⋮⋮"</div>
                                        <div class="source-info">
                                            <span class="source-name">{health.provider}</span>
                                            <div class="source-stats">
                                                <span class=format!("success-rate {}", if success_rate >= 80 { "good" } else if success_rate >= 50 { "warning" } else { "bad" })>
                                                    "{success_rate}% success"
                                                </span>
                                                <span class="latency">"Avg: "{health.avg_latency_ms}"ms"</span>
                                                <span class="fail-count">"Fails: "{health.fail_count}</span>
                                            </div>
                                        </div>
                                        <div class="source-status">
                                            {if is_healthy { "✓ Healthy" } else { "✗ Degraded" }}
                                        </div>
                                    </div>
                                }
                            }).collect_view()}
                        </div>

                        <div class="source-reorder-hint">
                            "Drag the ⋮⋮ handles to reorder sources by priority. Changes save automatically."
                        </div>
                    }
                }>
                    <div class="skeleton-list">
                        { (0..5).map(|_| view! { <div class="skeleton-source-item" /> }).collect_view() }
                    </div>
                </Show>
            </div>

            <div class="settings-section">
                <h3>"Trakt Integration"</h3>
                <p class="settings-description">"Sync your watchlist, ratings, and progress with Trakt.tv"</p>

                <div class="settings-item">
                    <span class="settings-label">"Trakt Sync"</span>
                    <Button class="btn-primary" on_click=handle_trakt_sync disabled=trakt_syncing>
                        {move || if trakt_syncing.get() { "Syncing..." } else { "Sync Now" }}
                    </Button>
                </div>

                {move || trakt_message.get().map(|msg| view! {
                    <div class="settings-message">{msg}</div>
                })}
            </div>

            <div class="settings-section">
                <h3>"Mood Preferences"</h3>
                <p class="settings-description">"Set your current mood to get personalized recommendations"</p>

                <div class="mood-picker">
                    {MOODS.iter().map(|mood| {
                        let is_selected = current_mood.get().as_deref() == Some(&mood.to_string());
                        view! {
                            <button
                                class=format!("mood-btn {}", if is_selected { "active" } else { "" })
                                on:click=move |_| handle_mood_select(*mood)
                            >
                                <span class="mood-icon">{mood_icon(*mood)}</span>
                                <span class="mood-label">{format!("{:?}", mood)}</span>
                            </button>
                        }
                    }).collect_view()}
                </div>

                {move || current_mood.get().map(|m| view! {
                    <p class="current-mood">"Current: "{m}</p>
                })}
            </div>

            <div class="settings-section">
                <h3>"Account"</h3>

                <div class="settings-item">
                    <span class="settings-label">"Watchlist & Progress"</span>
                    <span class="settings-value">"Synced to your account"</span>
                </div>

                <div class="settings-item">
                    <span class="settings-label">"Sign Out"</span>
                    <Button class="btn-danger btn-sm" on_click=handle_logout>"Sign Out"</Button>
                </div>

                <div class="settings-item">
                    <span class="settings-label">"Reset to defaults"</span>
                    <Button class="btn-danger btn-sm" on_click=reset_handler>"Reset"</Button>
                </div>
            </div>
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

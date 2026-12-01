use leptos::*;
use leptos_router::*;
use crate::components::{Home, Search, TitleDetail, Player, Nav};

#[component]
pub fn App() -> impl IntoView {
    view! {
        <Router>
            <Routes>
                <Route path="/" view=Home />
                <Route path="/search" view=Search />
                <Route path="/title/:id" view=TitleDetailPage />
                <Route path="/player/:id" view=PlayerPage />
                <Route path="/*any" view=NotFound />
            </Routes>
        </Router>
    }
}

#[component]
fn TitleDetailPage() -> impl IntoView {
    let params = use_params_map();
    let id = move || {
        params.get().get("id").and_then(|v| v.parse::<u32>().ok()).unwrap_or(0)
    };
    
    let handle_close = move |_| {
        let navigate = use_navigate();
        let _ = navigate("/", Default::default());
    };
    
    let handle_play = move |url: String| {
        // Player will handle the URL
        let _ = url;
    };
    
    view! {
        <TitleDetail 
            title_id=id() 
            on_close=Callback::new(handle_close)
            on_play=Callback::new(handle_play)
        />
    }
}

#[component]
fn PlayerPage() -> impl IntoView {
    let params = use_params_map();
    let id = move || {
        params.get().get("id").and_then(|v| v.parse::<u32>().ok()).unwrap_or(0)
    };
    
    let (source_url, set_source_url) = create_signal::<Option<String>>(None);
    let (loading, set_loading) = create_signal(true);
    let (error, set_error) = create_signal::<Option<String>>(None);
    
    create_effect(move |_| {
        let title_id = id();
        if title_id > 0 {
            set_loading.set(true);
            spawn_local(async move {
                match crate::api::fetch_sources(title_id).await {
                    Ok(sources) => {
                        if let Some(first) = sources.first() {
                            set_source_url.set(Some(first.url.clone()));
                        } else {
                            set_error.set(Some("No sources available".to_string()));
                        }
                        set_loading.set(false);
                    }
                    Err(e) => {
                        set_error.set(Some(e));
                        set_loading.set(false);
                    }
                }
            });
        }
    });
    
    let handle_close = move |_| {
        let navigate = use_navigate();
        let _ = navigate(&format!("/title/{}", id()), Default::default());
    };

    let handle_player_close = move |_| {
        let navigate = use_navigate();
        let _ = navigate(&format!("/title/{}", id()), Default::default());
    };

    view! {
        <div class="app">
            <Show when=move || loading.get() fallback=move || view! { <div class="loading">"Loading player..."</div> }>
                <Show when=move || source_url.get().is_some() fallback=move || view! { 
                    <div class="player-error">
                        {move || error.get().unwrap_or_else(|| "No source available".to_string())}
                        <button class="btn btn-red" on:click=handle_close>"Back"</button>
                    </div>
                }>
                    {move || source_url.get().map(|url| view! {
                        <Player 
                            src=url 
                            on_close=Callback::new(handle_player_close)
                        />
                    })}
                </Show>
            </Show>
        </div>
    }
}

#[component]
fn NotFound() -> impl IntoView {
    let handle_home = move |_| {
        let navigate = use_navigate();
        let _ = navigate("/", Default::default());
    };
    
    view! {
        <div class="app">
            <Nav />
            <main style="padding: 4rem; text-align: center;">
                <h1>"404 - Not Found"</h1>
                <p>"The page you're looking for doesn't exist."</p>
                <button class="btn btn-red" on:click=handle_home>"Go Home"</button>
            </main>
        </div>
    }
}
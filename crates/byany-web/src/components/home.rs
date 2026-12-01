use leptos::*;
use leptos_router::*;
use crate::components::{Nav, Hero, GenreFilter, MovieRow, MoodPicker};
use crate::types::{MovieCardData, SearchResult};
use crate::api::{fetch_by_genre, fetch_by_mood};
use byany_common::Mood;

#[component]
pub fn Home() -> impl IntoView {
    let (genre, set_genre) = create_signal("All".to_string());
    let (mood, set_mood) = create_signal::<Option<Mood>>(None);
    let (featured, set_featured) = create_signal::<Option<SearchResult>>(None);
    let (picks, set_picks) = create_signal::<Vec<MovieCardData>>(Vec::new());
    let (trending, set_trending) = create_signal::<Vec<MovieCardData>>(Vec::new());
    let (classics, set_classics) = create_signal::<Vec<MovieCardData>>(Vec::new());
    
    let navigate = use_navigate();
    
    let handle_play = Callback::new(move |id: u32| {
        let navigate = use_navigate();
        navigate(&format!("/player/{id}"), Default::default());
    });
    
    let handle_info = Callback::new(move |id: u32| {
        let navigate = use_navigate();
        navigate(&format!("/title/{id}"), Default::default());
    });
    
    // Load initial data
    create_effect(move |_| {
        spawn_local(async move {
            // Load featured
            if let Ok(titles) = crate::api::fetch_featured().await {
                if let Some(first) = titles.first() {
                    set_featured.set(Some(first.clone()));
                }
            }
            
            // Load picks (using featured as placeholder)
            if let Ok(titles) = crate::api::fetch_featured().await {
                let picks_data: Vec<MovieCardData> = titles.iter().take(5).map(|t| t.into()).collect();
                set_picks.set(picks_data);
            }
            
            // Load trending
            if let Ok(titles) = fetch_by_genre("Action").await {
                let trending_data: Vec<MovieCardData> = titles.iter().take(10).map(|t| t.into()).collect();
                set_trending.set(trending_data);
            }
            
            // Load classics
            if let Ok(titles) = fetch_by_genre("Drama").await {
                let classics_data: Vec<MovieCardData> = titles.iter().take(10).map(|t| t.into()).collect();
                set_classics.set(classics_data);
            }
        });
    });
    
    // Reload when genre changes
    create_effect(move |_| {
        let g = genre.get();
        if g != "All" {
            spawn_local(async move {
                if let Ok(titles) = fetch_by_genre(&g).await {
                    let data: Vec<MovieCardData> = titles.iter().take(10).map(|t| t.into()).collect();
                    set_trending.set(data);
                }
            });
        }
    });
    
    // Reload when mood changes
    create_effect(move |_| {
        if let Some(m) = mood.get() {
            let mood_str = m.to_string();
            spawn_local(async move {
                if let Ok(titles) = fetch_by_mood(&mood_str).await {
                    let data: Vec<MovieCardData> = titles.iter().take(10).map(|t| t.into()).collect();
                    set_trending.set(data);
                }
            });
        }
    });
    
    view! {
        <div class="app">
            <Nav />
            <main id="rows">
                <Hero 
                    featured_title=featured.get() 
                    on_play=handle_play 
                    on_info=handle_info 
                />
                <GenreFilter selected=genre set_selected=set_genre />
                <MoodPicker selected=mood set_selected=set_mood />
                
                <Show when=move || !picks.get().is_empty() fallback=|| view! { <div class="loading">"Loading picks..."</div> }>
                    <MovieRow 
                        title="Bam's Picks — Featured Series & Films".to_string()
                        subtitle="The five that define the vault".to_string()
                        movies=picks.get()
                    />
                </Show>
                
                <Show when=move || !trending.get().is_empty()>
                    <MovieRow 
                        title="Trending Now".to_string()
                        subtitle="What's hot this week".to_string()
                        movies=trending.get()
                    />
                </Show>
                
                <Show when=move || !classics.get().is_empty()>
                    <MovieRow 
                        title="Bamwood Classics".to_string()
                        subtitle="The ones everybody quotes, always on".to_string()
                        movies=classics.get()
                    />
                </Show>
                
                <div class="split">
                    <section class="panel" id="productions">
                        <span class="kicker">"Bamwood Productions"</span>
                        <h2>"From Blanco Bam"</h2>
                        <p>"BAMWOOD is Blanco Bam's own streaming spot — a home built for movie nights that don't miss. Every title here is hand-picked, from billion-dollar blockbusters to the crime classics and horror deep cuts that never leave the rotation."</p>
                        <ul>
                            <li><b>"Bam's Picks"</b> " — the five that define the vault"</li>
                            <li><b>"Premieres"</b> " — the biggest new arrivals, front and center"</li>
                            <li><b>"Classics"</b> " — the ones everybody quotes, always on"</li>
                        </ul>
                    </section>
                </div>
            </main>
            <footer id="contact">
                <div class="foot">
                    <div>
                        <A href="/" class="logo">"BAM"<span>"WOOD"</span></A>
                        <p>"Press play. Vibe out. Blanco Bam's movie streaming platform."</p>
                    </div>
                    <nav attr:aria-label="Explore">
                        <h3>"Explore"</h3>
                        <A href="/">"Home"</A>
                        <A href="/distributions">"Distributions"</A>
                        <A href="/productions">"Productions"</A>
                    </nav>
                    <nav attr:aria-label="The Vault">
                        <h3>"The Vault"</h3>
                        <A href="/productions">"Bamwood Productions"</A>
                        <A href="#picks">"Bam's Picks"</A>
                        <A href="#trending">"Trending Now"</A>
                        <A href="#classics">"Bamwood Classics"</A>
                    </nav>
                </div>
            </footer>
        </div>
    }
}
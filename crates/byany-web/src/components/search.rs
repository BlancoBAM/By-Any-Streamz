use leptos::*;
use leptos_router::*;
use crate::components::{Nav, MovieRow};
use crate::types::MovieCardData;
use crate::api::fetch_search;
use wasm_bindgen::JsCast;

#[component]
pub fn Search() -> impl IntoView {
    let query = use_query_map();
    let (results, set_results) = create_signal::<Vec<MovieCardData>>(Vec::new());
    let (loading, set_loading) = create_signal(false);
    let (error, set_error) = create_signal::<Option<String>>(None);
    
    // Get search query from URL
    let search_query = move || {
        query.get().get("q").cloned().unwrap_or_default()
    };
    
    // Perform search when query changes
    create_effect(move |_| {
        let q = search_query();
        if !q.is_empty() {
            set_loading.set(true);
            set_error.set(None);
            let q_clone = q.clone();
            spawn_local(async move {
                match fetch_search(&q_clone).await {
                    Ok(titles) => {
                        let data: Vec<MovieCardData> = titles.iter().map(|t| t.into()).collect();
                        set_results.set(data);
                        set_loading.set(false);
                    }
                    Err(e) => {
                        set_error.set(Some(e));
                        set_loading.set(false);
                    }
                }
            });
        } else {
            set_results.set(Vec::new());
        }
    });
    
    let handle_search = move |ev: leptos::ev::SubmitEvent| {
        ev.prevent_default();
        let navigate = use_navigate();
        let target = ev.target();
        if let Some(target_elem) = target {
            if let Some(form) = target_elem.dyn_into::<web_sys::HtmlFormElement>().ok() {
                let input = form.query_selector("input[type=search]").ok().flatten();
                if let Some(input) = input {
                    if let Some(input_elem) = input.dyn_into::<web_sys::HtmlInputElement>().ok() {
                        let value = input_elem.value();
                        if !value.is_empty() {
                            navigate(&format!("/search?q={}", value), Default::default());
                        }
                    }
                }
            }
        }
    };
    
    view! {
        <div class="app">
            <Nav />
            <main id="rows" style="padding-top: 2rem;">
                <div class="search-header">
                    <form on:submit=handle_search class="search-form">
                        <svg width="20" height="20" viewBox="0 0 24 24" fill="none" stroke="#9db4d8" stroke-width="2" aria_hidden="true">
                            <circle cx="11" cy="11" r="7"></circle>
                            <path d="m20 20-3.8-3.8"></path>
                        </svg>
                        <input 
                            type="search" 
                            placeholder="Search movies & shows…" 
                            value=search_query
                            attr:aria-label="Search movies and shows"
                        />
                    </form>
                </div>
                
                <Show when=move || loading.get() fallback=|| view! { <div class="loading">"Searching..."</div> }>
                    <div class="search-results">
                        {move || {
                            let q = search_query();
                            if !results.get().is_empty() {
                                view! {
                                    <MovieRow 
                                        title="Search Results".to_string()
                                        subtitle=format!("Found {} titles", results.get().len())
                                        movies=results.get()
                                    />
                                }.into_view()
                            } else if !q.is_empty() {
                                view! { <div class="empty">"No results for \""{q}"\""</div> }.into_view()
                            } else {
                                view! { <div class="empty">"Start typing to search..."</div> }.into_view()
                            }
                        }}
                        
                        <Show when=move || error.get().is_some()>
                            <div class="search-error">
                                {move || error.get().unwrap_or_default()}
                            </div>
                        </Show>
                    </div>
                </Show>
            </main>
        </div>
    }
}
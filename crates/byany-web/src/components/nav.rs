use leptos::*;
use leptos_router::*;

#[component]
pub fn Nav() -> impl IntoView {
    view! {
        <header class="nav">
            <A href="/" class="logo" attr:aria-label="BAMWOOD home">
                "BAM"<span>"WOOD"</span>
            </A>
            <nav class="nav-links" attr:aria-label="Main">
                <A href="/" class="active">"Home"</A>
                <A href="/distributions">"Distributions"</A>
                <A href="/productions">"Productions"</A>
                <A href="/contact">"Contact Us"</A>
            </nav>
            <label class="nav-search">
                <svg width="17" height="17" viewBox="0 0 24 24" fill="none" stroke="#9db4d8" stroke-width="2.4" stroke-linecap="round" aria_hidden="true">
                    <circle cx="11" cy="11" r="7"></circle>
                    <path d="m20 20-3.8-3.8"></path>
                </svg>
                <input 
                    type="search" 
                    placeholder="Search movies & shows…" 
                    attr:aria-label="Search movies and shows" 
                    on:input=move |ev| {
                        let target = event_target::<web_sys::HtmlInputElement>(&ev);
                        let value = target.value();
                        if !value.is_empty() {
                            let navigate = leptos_router::use_navigate();
                            navigate(&format!("/search?q={}", value), Default::default());
                        }
                    }
                />
            </label>
            <div class="avatar-dot" aria_hidden="true">"BB"</div>
        </header>
    }
}
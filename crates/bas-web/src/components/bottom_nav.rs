use leptos::*;
use leptos_router::*;

#[component]
pub fn BottomNav() -> impl IntoView {
    let pathname = use_location().pathname;

    let is_active = move |route: &str| {
        pathname.get() == route || pathname.get().starts_with(&format!("{}/", route))
    };

    view! {
        <nav class="app-bottom-nav">
            <a
                href="/"
                class=move || if is_active("/") { "bottom-nav-item active" } else { "bottom-nav-item" }
                aria-label="Home"
            >
                <svg viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round" stroke-linejoin="round"><path d="M3 9l9-7 9 7v11a2 2 0 0 1-2 2H5a2 2 0 0 1-2-2z" /><polyline points="9 22 9 12 15 12 15 22" /></svg>
                <span>"Home"</span>
            </a>
            <a
                href="/search"
                class=move || if is_active("/search") { "bottom-nav-item active" } else { "bottom-nav-item" }
                aria-label="Search"
            >
                <svg viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round" stroke-linejoin="round"><circle cx="11" cy="11" r="8" /><path d="m21 21-4.3-4.3" /></svg>
                <span>"Search"</span>
            </a>
            <a
                href="/movies"
                class=move || if is_active("/movies") { "bottom-nav-item active" } else { "bottom-nav-item" }
                aria-label="Movies"
            >
                <svg viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round" stroke-linejoin="round"><polygon points="3 2 12 22 21 2" /><line x1="12" y1="22" x2="12" y2="2" /></svg>
                <span>"Movies"</span>
            </a>
            <a
                href="/tv"
                class=move || if is_active("/tv") { "bottom-nav-item active" } else { "bottom-nav-item" }
                aria-label="TV"
            >
                <svg viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round" stroke-linejoin="round"><rect x="2" y="3" width="20" height="14" rx="2" ry="2" /><line x1="8" y1="21" x2="16" y2="21" /><line x1="12" y1="17" x2="12" y2="21" /></svg>
                <span>"TV"</span>
            </a>
            <a
                href="/watchlist"
                class=move || if is_active("/watchlist") { "bottom-nav-item active" } else { "bottom-nav-item" }
                aria-label="Watchlist"
            >
                <svg viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round" stroke-linejoin="round"><path d="M21 19V5a2 2 0 0 0-2-2H5a2 2 0 0 0-2 2v14" /><path d="M17 12a5 5 0 0 1-10 0" /><path d="M22 19H2" /></svg>
                <span>"Watchlist"</span>
            </a>
            <a
                href="/recommendations"
                class=move || if is_active("/recommendations") { "bottom-nav-item active" } else { "bottom-nav-item" }
                aria-label="Recommendations"
            >
                <svg viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round" stroke-linejoin="round"><circle cx="12" cy="12" r="10" /><path d="M12 6v6l4 2" /></svg>
                <span>"For You"</span>
            </a>
            <a
                href="/settings"
                class=move || if is_active("/settings") { "bottom-nav-item active" } else { "bottom-nav-item" }
                aria-label="Settings"
            >
                <svg viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round" stroke-linejoin="round"><circle cx="12" cy="12" r="3" /><path d="M19.4 15a1.65 1.65 0 0 0 .33 1.82l.06.06a2 2 0 0 1 0 2.83 2 2 0 0 1-2.83 0l-.06-.06a1.65 1.65 0 0 0-1.82-.33 1.65 1.65 0 0 0-1 1.51V21a2 2 0 0 1-2 2h-4a2 2 0 0 1-2-2v-4a1.65 1.65 0 0 0-1-1.51 1.65 1.65 0 0 0-1.82.33l-.06.06a2 2 0 0 1-2.83 0 2 2 0 0 1 0-2.83l.06-.06a1.65 1.65 0 0 0 .33-1.82 1.65 1.65 0 0 0-1.51-1h-4a2 2 0 0 1-2-2v-4a2 2 0 0 1 2-2h4a1.65 1.65 0 0 0 1.51-1 1.65 1.65 0 0 0-.33-1.82l-.06-.06a2 2 0 0 1 0-2.83 2 2 0 0 1 2.83 0l.06.06a1.65 1.65 0 0 0 1.82-.33h4a1.65 1.65 0 0 0 1 1.51z" /></svg>
                <span>"Settings"</span>
            </a>
        </nav>
    }
}

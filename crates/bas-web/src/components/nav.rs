use leptos::*;
use leptos_router::*;
use crate::ui::*;
use crate::ThemeState;

#[component]
pub fn SidebarNav() -> impl IntoView {
    let theme = use_context::<ThemeState>().expect("theme context");
    let (sidebar_open, set_sidebar_open) = create_signal(false);

    let toggle_sidebar = move |_| {
        set_sidebar_open.update(|s| *s = !*s);
    };

    let close_sidebar = move |_| {
        set_sidebar_open.set(false);
    };

    view! {
        <div class="sidebar-backdrop" class:open=sidebar_open on:click=close_sidebar></div>
        <button class="sidebar-toggle" on:click=toggle_sidebar aria-label="Open menu">
            <svg width="24" height="24" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round" stroke-linejoin="round">
                <line x1="3" y1="12" x2="21" y2="12" />
                <line x1="3" y1="6" x2="21" y2="6" />
                <line x1="3" y1="18" x2="21" y2="18" />
            </svg>
        </button>

        <nav class="app-sidebar" class:open=sidebar_open>
            <div class="sidebar-header">
                <div class="sidebar-logo">"BAM<span style='color:var(--accent)'>WOOD</span>"</div>
                <button class="btn-ghost btn-sm" on:click=close_sidebar style="margin-left:auto;">"✕"</button>
            </div>

            <div class="sidebar-nav">
                <div class="sidebar-section">
                    <div class="sidebar-section-title">"Browse"</div>
                    <a href="/" class="sidebar-item active">
                        <svg viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round" stroke-linejoin="round"><path d="M3 9l9-7 9 7v11a2 2 0 0 1-2 2H5a2 2 0 0 1-2-2z" /><polyline points="9 22 9 12 15 12 15 22" /></svg>
                        "Home"
                    </a>
                    <a href="/movies" class="sidebar-item">
                        <svg viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round" stroke-linejoin="round"><polygon points="3 2 12 22 21 2" /><line x1="12" y1="22" x2="12" y2="2" /></svg>
                        "Movies"
                    </a>
                    <a href="/tv" class="sidebar-item">
                        <svg viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round" stroke-linejoin="round"><rect x="2" y="3" width="20" height="14" rx="2" ry="2" /><line x1="8" y1="21" x2="16" y2="21" /><line x1="12" y1="17" x2="12" y2="21" /></svg>
                        "TV Shows"
                    </a>
                    <a href="/search" class="sidebar-item">
                        <svg viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round" stroke-linejoin="round"><circle cx="11" cy="11" r="8" /><path d="m21 21-4.3-4.3" /></svg>
                        "Search"
                    </a>
                </div>

                <div class="sidebar-section">
                    <div class="sidebar-section-title">"Categories"</div>
                    <a href="/movies?genre=Action" class="sidebar-item">
                        <svg viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round" stroke-linejoin="round"><circle cx="12" cy="8" r="7" /><polyline points="8.21 13.89 7 23 12 20 17 23 15.79 13.88" /></svg>
                        "Action"
                    </a>
                    <a href="/movies?genre=Animation" class="sidebar-item">
                        <svg viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round" stroke-linejoin="round"><path d="M19 21V1a2 2 0 0 0-2-2H7a2 2 0 0 0-2 2v3h10v3h-3v4h3v5z" /><path d="M3 16l5-5 5 5M18 13l-5 5M5 13l5 5" /></svg>
                        "Animation"
                    </a>
                    <a href="/movies?genre=Horror" class="sidebar-item">
                        <svg viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round" stroke-linejoin="round"><path d="M12 3C7 3 4.93 4.73 4 7.31 3.43 11.26 8 15.55 12 19c4 3.45 8.57-.74 8-11.69C19.07 4.73 17 3 12 3Z" /><line x1="12" y1="9" x2="12" y2="13" /><line x1="8" y1="13.01" x2="8" y2="13.01" /><line x1="16" y1="13.01" x2="16" y2="13.01" /></svg>
                        "Horror"
                    </a>
                    <a href="/movies?genre=Sci-Fi" class="sidebar-item">
                        <svg viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round" stroke-linejoin="round"><rect x="2" y="3" width="20" height="14" rx="2" ry="2" /><line x1="8" y1="21" x2="3" y2="21" /><line x1="19" y1="21" x2="16" y2="21" /><polyline points="3 10 17 15 23 9" /></svg>
                        "Sci-Fi"
                    </a>
                    <a href="/movies?genre=Documentary" class="sidebar-item">
                        <svg viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round" stroke-linejoin="round"><circle cx="12" cy="12" r="10" /><line x1="12" y1="2" x2="12" y2="22" /><line x1="2" y1="12" x2="22" y2="12" /></svg>
                        "Documentary"
                    </a>
                </div>

                <div class="sidebar-section">
                    <div class="sidebar-section-title">"Special"</div>
                    <a href="/movies?sort=top_rated" class="sidebar-item">
                        <svg viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round" stroke-linejoin="round"><circle cx="12" cy="12" r="10" /><polyline points="12 6 12 18 15 15 9 18 9 6" /></svg>
                        "Top Rated"
                    </a>
                    <a href="/movies?sort=newest" class="sidebar-item">
                        <svg viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round" stroke-linejoin="round"><path d="M14 2H6a2 2 0 0 0-2 2v16a2 2 0 0 0 2 2h12a2 2 0 0 0 2-2V8z" /><polyline points="14 2 14 8 20 8" /></svg>
                        "Newest"
                    </a>
                </div>
            </div>

            <div class="sidebar-footer">
                <div class="settings-item" style="padding:0.75rem 1rem;">
                    <span class="settings-label" style="font-size:0.85rem;">"Settings"</span>
                    <a href="/settings" style="color:var(--accent);font-weight:600;">"Open settings"</a>
                </div>
            </div>
        </nav>
    }
}

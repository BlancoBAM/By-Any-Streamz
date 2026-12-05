use crate::types::SearchResult;
use leptos::*;

#[component]
pub fn Card(children: Children) -> impl IntoView {
    view! {
        <div class="card">
            {children()}
        </div>
    }
}

#[component]
pub fn CardHeader(children: Children) -> impl IntoView {
    view! {
        <div class="card-header">
            {children()}
        </div>
    }
}

#[component]
pub fn CardBody(children: Children) -> impl IntoView {
    view! {
        <div class="card-body">
            {children()}
        </div>
    }
}

#[component]
pub fn CardFooter(children: Children) -> impl IntoView {
    view! {
        <div class="card-footer">
            {children()}
        </div>
    }
}

#[component]
pub fn SkeletonMovie() -> impl IntoView {
    view! {
        <div class="skeleton-movie">
            <div class="skeleton-poster"></div>
            <div class="skeleton-text wide"></div>
            <div class="skeleton-text narrow"></div>
        </div>
    }
}

#[component]
pub fn SkeletonGrid(count: usize) -> impl IntoView {
    let items: Vec<_> = (0..count)
        .map(|_| {
            view! {
                <div class="skeleton-movie">
                    <div class="skeleton-poster"></div>
                    <div class="skeleton-text wide"></div>
                    <div class="skeleton-text narrow"></div>
                </div>
            }
        })
        .collect();
    view! {
        <div class="skeleton-grid">
            {items}
        </div>
    }
}

use leptos::MaybeSignal;

#[component]
pub fn Button(
    #[prop(optional)] class: Option<&'static str>,
    #[prop(optional)] on_click: Option<Callback<()>>,
    #[prop(optional, into)] disabled: MaybeSignal<bool>,
    children: Children,
) -> impl IntoView {
    let cls = class.unwrap_or("btn");
    let is_disabled = disabled.get();
    let handle_click = move |_| {
        if !is_disabled {
            let _ = on_click.as_ref().map(|cb| cb.call(()));
        }
    };
    view! {
        <button class=cls on:click=handle_click disabled=is_disabled>
            {children()}
        </button>
    }
}

#[component]
pub fn Badge(#[prop(optional)] class: Option<&'static str>, children: Children) -> impl IntoView {
    let cls = class.unwrap_or("badge");
    view! {
        <span class=cls>
            {children()}
        </span>
    }
}

#[component]
pub fn Dialog(
    #[prop(optional)] open: Option<bool>,
    #[prop(optional)] on_close: Option<Callback<()>>,
    children: Children,
) -> impl IntoView {
    let is_open = open.unwrap_or(false);
    let handle_close = move |_| {
        if let Some(cb) = &on_close {
            cb.call(());
        }
    };

    view! {
        <div class=move || if is_open { "dialog-overlay" } else { "dialog-overlay sf-hidden" } on:click=handle_close>
            <div class="dialog" on:click=move |ev| ev.stop_propagation()>
                <button class="dialog-close" on:click=handle_close>"✕"</button>
                <div class="dialog-body">
                    {children()}
                </div>
            </div>
        </div>
    }
}

/// Poster card used by every grid and rail. Links to the title's detail page.
#[component]
pub fn MovieCard(
    movie: SearchResult,
    /// Watch progress 0-100; renders a progress bar when set.
    #[prop(optional)]
    progress: Option<f32>,
) -> impl IntoView {
    let poster = crate::types::poster_url(movie.poster_path.as_deref(), "w500");
    let rating = crate::types::format_rating(movie.rating);
    let year = movie
        .release_year
        .map(|y| y.to_string())
        .unwrap_or_default();
    let href = crate::types::detail_href(&movie.kind, movie.tmdb_id);
    let kind = crate::types::kind_label(&movie.kind);

    view! {
        <a class="movie-card" href=href>
            <div class="movie-poster">
                <img src=poster alt=format!("{} poster", movie.title) loading="lazy" />
                <div class="movie-kind-badge">{kind}</div>
                <div class="movie-rating-badge">{rating}</div>
                {progress.map(|p| view! {
                    <div class="movie-progress" aria-hidden="true">
                        <span style=format!("width:{:.0}%", p.clamp(0.0, 100.0))></span>
                    </div>
                })}
            </div>
            <div class="movie-info">
                <div class="movie-title">{movie.title}</div>
                <div class="movie-year">{year}</div>
            </div>
        </a>
    }
}

/// Horizontal, scroll-snapping row of poster cards (Figma OTT "rail").
#[component]
pub fn Rail(
    title: &'static str,
    #[prop(optional)] subtitle: Option<&'static str>,
    children: Children,
) -> impl IntoView {
    view! {
        <section class="rail" aria-label=title>
            <header class="rail-head">
                <h2>{title}</h2>
                {subtitle.map(|s| view! { <p>{s}</p> })}
            </header>
            <div class="rail-track">
                {children()}
            </div>
        </section>
    }
}

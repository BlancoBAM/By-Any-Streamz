use crate::types::SearchResult;
use leptos::*;
use leptos_router::*;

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
use leptos::*;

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
            if let Some(cb) = &on_click {
                cb.call(());
            }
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

#[component]
pub fn MovieCard(movie: SearchResult) -> impl IntoView {
    let poster_path = movie.poster_path.clone().unwrap_or_default();
    let poster = if poster_path.is_empty() {
        crate::types::poster_url(None, "w500")
    } else {
        crate::types::poster_url(Some(&poster_path), "w500")
    };
    let rating = movie
        .rating
        .map(|r| format!("{:.1}", r))
        .unwrap_or_else(|| "N/A".to_string());
    let year = movie
        .release_year
        .map(|y| y.to_string())
        .unwrap_or_default();
    let kind = movie.kind.clone();

    view! {
        <div class="movie-card">
            <div class="movie-poster">
                <img src=poster alt=format!("{} poster", movie.title) />
                <div class="movie-kind-badge">{kind}</div>
                <div class="movie-rating-badge">{rating}</div>
            </div>
            <div class="movie-info">
                <div class="movie-title">{movie.title}</div>
                <div class="movie-year">{year}</div>
            </div>
        </div>
    }
}

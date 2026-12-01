use leptos::*;
use leptos_router::*;
use crate::types::MovieCardData;
use byany_common::TitleKind;

#[component]
pub fn MovieCard(data: MovieCardData) -> impl IntoView {
    let title = data.title.clone();
    let title_for_alt = title.clone();
    let title_for_h3 = title.clone();
    let poster_url = crate::types::poster_url(data.poster_path.as_ref(), "w500");
    let rating = crate::types::format_rating(data.rating);
    let year = crate::types::format_year(data.release_year);
    let kind_str = match data.kind {
        TitleKind::Movie => "Movie",
        TitleKind::Series => "Series",
    };
    let genres = data.genres.join(" / ");
    let tmdb_id = data.tmdb_id;
    
    view! {
        <A href=format!("/title/{}", tmdb_id) class="card" attr:aria-label=format!("View details for {}", title)>
            <span class="poster">
                <img src=poster_url width="500" height="750" alt=format!("{} poster", title_for_alt) loading="lazy" />
                <span class="rate">
                    <svg width="12" height="12" viewBox="0 0 24 24" fill="currentColor" aria_hidden="true">
                        <path d="M12 2.5l2.9 6 6.6.9-4.8 4.6 1.2 6.5L12 17.4 6.1 20.5l1.2-6.5L2.5 9.4l6.6-.9z"></path>
                    </svg>
                    {rating}
                </span>
                <span class="hov">
                    <span class="ring">
                        <svg width="20" height="20" viewBox="0 0 24 24" fill="currentColor" aria_hidden="true">
                            <path d="M7 4.8v14.4c0 .9 1 1.5 1.8 1L20 13a1.2 1.2 0 0 0 0-2L8.8 3.9C8 3.4 7 4 7 4.8Z"></path>
                        </svg>
                    </span>
                </span>
            </span>
            <h3>{title_for_h3}</h3>
            <p class="meta"><b>{year}</b> " · " {kind_str} " · " {genres}</p>
        </A>
    }
}
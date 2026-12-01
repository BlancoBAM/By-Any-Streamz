use leptos::*;
use crate::components::MovieCard;
use crate::types::MovieCardData;

#[component]
pub fn MovieRow(
    title: String,
    subtitle: String,
    movies: Vec<MovieCardData>,
) -> impl IntoView {
    if movies.is_empty() {
        return view! { <div class="row">"No movies found" </div> }.into_any();
    }
    
    view! {
        <section class="row" id={title.to_lowercase().replace(' ', "-")}>
            <div class="row-head">
                <h2>{title}</h2>
                <p>{subtitle}</p>
            </div>
            <div class="grid">
                {movies.into_iter().map(|movie| view! { <MovieCard data=movie /> }).collect::<Vec<_>>()}
            </div>
        </section>
    }.into_any()
}
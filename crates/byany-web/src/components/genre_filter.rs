use leptos::*;
use crate::types::GENRES;

#[component]
pub fn GenreFilter(
    selected: ReadSignal<String>,
    set_selected: WriteSignal<String>,
) -> impl IntoView {
    view! {
        <div class="filters" role="group" aria_label="Filter by genre">
            <span class="lbl">"Browse:"</span>
            {GENRES.iter().map(|genre| {
                let genre = *genre;
                let is_selected = move || selected.get() == genre;
                view! {
                    <button
                        class=move || format!("chip {}", if is_selected() { "on" } else { "" })
                        data_genre=genre
                        on:click=move |_| set_selected.set(genre.to_string())
                    >
                        {genre}
                    </button>
                }
            }).collect::<Vec<_>>()}
        </div>
    }
}